//! Request dispatch, protocol negotiation, and the local accept loop.
//!
//! Idle listeners wait for a Unix accept or an overlapped named-pipe connection.
//! A connection is admitted to a
//! worker before its frame is read, so one paused client cannot stall another.

use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use midway_core::{ErrorCode, MidwayError, MidwayPaths, SCHEMA_VERSION};
use midway_ipc::{IpcCodecError, IpcEnvelope, decode_frame, encode_frame};
use serde::{Deserialize, Serialize};

use crate::transport::TransportError;

/// Lowest protocol version this daemon selects.
pub const MIN_PROTOCOL_VERSION: u32 = 1;

/// Highest protocol version this daemon selects.
pub const MAX_PROTOCOL_VERSION: u32 = 1;

/// Maximum connections admitted beside the listening wait.
pub const WORKER_SLOTS: usize = 16;

const UNSUPPORTED_CODE: &str = "MW-IPC-001";

/// Wire-compatible superset of [`midway_ipc::IpcRequest`].
///
/// `since` is omitted when absent, so frames encoded as `IpcRequest` decode here.
/// A later subscriber can send `since` without changing the codec.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum DaemonRequest {
    /// Greeting that carries the requested protocol version.
    Hello {
        /// Requested protocol version.
        version: u32,
    },
    /// Readiness query that carries the requested protocol version.
    Status {
        /// Requested protocol version.
        version: u32,
    },
    /// Event subscription. `since` is optional and absent on current codec frames.
    SubscribeEvents {
        /// Requested protocol version.
        version: u32,
        /// Exclusive cursor requested by a future subscriber.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        since: Option<u64>,
    },
}

impl DaemonRequest {
    /// Returns the protocol version carried by this request.
    pub fn requested_version(&self) -> u32 {
        match self {
            Self::Hello { version }
            | Self::Status { version }
            | Self::SubscribeEvents { version, .. } => *version,
        }
    }

    /// Returns the subscription cursor when this request is `SubscribeEvents`.
    pub fn since(&self) -> Option<u64> {
        match self {
            Self::SubscribeEvents { since, .. } => *since,
            Self::Hello { .. } | Self::Status { .. } => None,
        }
    }
}

/// Successful replies and the structured unsupported-version payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum DaemonReply {
    /// Selected protocol version for a supported Hello.
    Hello {
        /// Numeric protocol version selected by the daemon. This release selects `1`.
        protocol_version: u32,
    },
    /// Inline negotiation plus the live serving instance.
    Status {
        /// Numeric protocol version selected by the daemon.
        protocol_version: u32,
        /// Process id of the serving daemon.
        pid: u32,
        /// Endpoint the listener actually bound.
        endpoint: String,
        /// Whether the accept loop has been marked ready.
        ready: bool,
    },
    /// Requested version is outside `[MIN_PROTOCOL_VERSION, MAX_PROTOCOL_VERSION]`.
    Unsupported {
        /// Stable catalog code `MW-IPC-001`.
        code: String,
        /// Inclusive lower bound of the supported range.
        min: u32,
        /// Inclusive upper bound of the supported range.
        max: u32,
    },
}

/// What the connection loop should do after the version check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DispatchDecision {
    /// Write this one reply and keep the connection.
    Reply(DaemonReply),
    /// Hand the live stream to the installed subscription hook.
    Subscribe {
        /// Cursor copied from the request.
        since: Option<u64>,
    },
}

/// Live facts a dispatcher needs from the serving instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerView {
    /// Process id of the serving daemon.
    pub pid: u32,
    /// Bound endpoint string.
    pub endpoint: String,
    /// Current readiness flag.
    pub ready: bool,
}

/// Checks `[1, 1]` before any business reply.
///
/// Out-of-range requests become [`DaemonReply::Unsupported`] and do not select a
/// protocol version. `SubscribeEvents` inside the range is returned to the caller
/// so the subscription hook, not this function, owns the stream.
pub fn dispatch_request(request: &DaemonRequest, view: &ServerView) -> DispatchDecision {
    let version = request.requested_version();
    if !(MIN_PROTOCOL_VERSION..=MAX_PROTOCOL_VERSION).contains(&version) {
        return DispatchDecision::Reply(DaemonReply::Unsupported {
            code: UNSUPPORTED_CODE.to_owned(),
            min: MIN_PROTOCOL_VERSION,
            max: MAX_PROTOCOL_VERSION,
        });
    }
    match request {
        DaemonRequest::Hello { .. } => DispatchDecision::Reply(DaemonReply::Hello {
            protocol_version: MAX_PROTOCOL_VERSION,
        }),
        DaemonRequest::Status { .. } => DispatchDecision::Reply(DaemonReply::Status {
            protocol_version: MAX_PROTOCOL_VERSION,
            pid: view.pid,
            endpoint: view.endpoint.clone(),
            ready: view.ready,
        }),
        DaemonRequest::SubscribeEvents { .. } => DispatchDecision::Subscribe {
            since: request.since(),
        },
    }
}

/// Failures from serving, connecting, or reading one negotiated reply.
#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    /// Local transport setup or peer authentication failed.
    #[error(transparent)]
    Transport(#[from] TransportError),
    /// A frame could not be encoded or decoded.
    #[error(transparent)]
    Codec(#[from] IpcCodecError),
    /// A byte transfer failed after the transport was established.
    #[error("daemon server I/O failed")]
    Io {
        /// Underlying transfer failure.
        #[source]
        source: io::Error,
    },
    /// A worker thread could not be created, or a worker panicked.
    #[error("daemon worker failed")]
    Spawn,
    /// The accept loop did not become ready before the caller deadline.
    #[error("daemon was not ready")]
    NotReady,
    /// A reply did not belong to the request that was just sent.
    #[error("daemon reply did not match the request")]
    Protocol,
    /// The process has no local daemon transport.
    #[cfg(not(any(unix, windows)))]
    #[error("this platform has no local daemon transport")]
    UnsupportedPlatform,
}

impl From<ServerError> for MidwayError {
    fn from(error: ServerError) -> Self {
        match error {
            ServerError::Transport(error) => Self::from(error),
            ServerError::Codec(error) => Self::from(error),
            ServerError::NotReady => {
                let code = ErrorCode::DaemonUnreachable;
                Self::new(code, code.entry().description)
            }
            ServerError::Protocol => {
                let code = ErrorCode::MalformedFrame;
                Self::new(code, code.entry().description)
            }
            ServerError::Io { .. } | ServerError::Spawn => {
                let code = ErrorCode::Internal;
                Self::new(code, code.entry().description)
            }
            #[cfg(not(any(unix, windows)))]
            ServerError::UnsupportedPlatform => {
                let code = ErrorCode::Internal;
                Self::new(code, code.entry().description)
            }
        }
    }
}

/// Decoded business requests observed by one serving instance.
#[derive(Debug, Default)]
pub struct RequestLog {
    requests: Mutex<Vec<DaemonRequest>>,
}

impl RequestLog {
    /// Creates an empty log.
    pub fn new() -> Self {
        Self {
            requests: Mutex::new(Vec::new()),
        }
    }

    /// Appends one successfully decoded request.
    pub fn record(&self, request: DaemonRequest) {
        lock_mut(&self.requests).push(request);
    }

    /// Returns the requests decoded so far, in arrival order.
    pub fn snapshot(&self) -> Vec<DaemonRequest> {
        lock_mut(&self.requests).clone()
    }
}

/// Callback invoked when the accept loop is about to wait, or after shutdown joins.
pub type LifecycleHook = Arc<dyn Fn() + Send + Sync>;

/// Bidirectional session handed to a subscription hook.
pub trait SessionIo: Read + Write + Send {
    /// Clones a blocking reader so a subscription can observe peer EOF while writing events.
    fn try_clone_reader(&self) -> io::Result<Box<dyn Read + Send>>;

    /// Wakes session I/O, including reads through a cloned reader.
    fn shutdown_io(&self);
}

#[cfg(unix)]
impl SessionIo for crate::transport::unix::UdsStream {
    fn try_clone_reader(&self) -> io::Result<Box<dyn Read + Send>> {
        self.inner().try_clone_reader()
    }

    fn shutdown_io(&self) {
        self.inner().shutdown_io();
    }
}

#[cfg(unix)]
impl SessionIo for std::os::unix::net::UnixStream {
    fn try_clone_reader(&self) -> io::Result<Box<dyn Read + Send>> {
        Ok(Box::new(self.try_clone()?))
    }

    fn shutdown_io(&self) {
        let _ = self.shutdown(std::net::Shutdown::Both);
    }
}

/// Cooperative stop signal for a handed-off subscription.
#[derive(Debug, Clone)]
pub struct ShutdownWatch {
    stopping: Arc<AtomicBool>,
}

impl ShutdownWatch {
    /// Reports whether serving has been asked to stop.
    pub fn is_stopping(&self) -> bool {
        self.stopping.load(Ordering::Acquire)
    }
}

/// Installed by a later event broker. FB-32 can supply this without editing dispatch.
pub trait SubscribeHandler: Send + Sync {
    /// Wakes subscriptions waiting for broker events before the server joins their workers.
    fn on_server_shutdown(&self) {}

    /// Owns `session` after `SubscribeEvents` has passed the version check.
    ///
    /// The hook writes the subscription reply itself. The server does not write one first.
    fn on_subscribe(
        &self,
        session: Box<dyn SessionIo>,
        request_id: String,
        since: Option<u64>,
        shutdown: ShutdownWatch,
    );
}

/// Knobs for one `serve` call.
pub struct ServeOptions {
    #[cfg(all(test, windows))]
    before_read: Option<LifecycleHook>,
    log: Option<Arc<RequestLog>>,
    subscribe: Option<Arc<dyn SubscribeHandler>>,
    on_ready: Option<LifecycleHook>,
    on_shutdown: Option<LifecycleHook>,
}

impl Default for ServeOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl ServeOptions {
    /// Serves with no observer, no subscription hook, and no lifecycle hooks.
    pub fn new() -> Self {
        Self {
            #[cfg(all(test, windows))]
            before_read: None,
            log: None,
            subscribe: None,
            on_ready: None,
            on_shutdown: None,
        }
    }

    /// Records every decoded business request.
    pub fn with_request_log(mut self, log: Arc<RequestLog>) -> Self {
        self.log = Some(log);
        self
    }

    /// Receives `SubscribeEvents` after the version check.
    pub fn with_subscribe_handler(mut self, handler: Arc<dyn SubscribeHandler>) -> Self {
        self.subscribe = Some(handler);
        self
    }

    /// Runs after the listener is bound and before the accept wait is marked ready.
    pub fn with_ready_hook(mut self, hook: LifecycleHook) -> Self {
        self.on_ready = Some(hook);
        self
    }

    /// Runs after workers have been joined.
    pub fn with_shutdown_hook(mut self, hook: LifecycleHook) -> Self {
        self.on_shutdown = Some(hook);
        self
    }
}

impl std::fmt::Debug for ServeOptions {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ServeOptions")
            .field("request_log", &self.log.is_some())
            .field("subscribe_handler", &self.subscribe.is_some())
            .field("on_ready", &self.on_ready.is_some())
            .field("on_shutdown", &self.on_shutdown.is_some())
            .finish()
    }
}

/// Connected client used by dispatch tests and later CLI adapters.
#[derive(Debug)]
pub struct DaemonClient {
    #[cfg(unix)]
    stream: crate::transport::unix::UdsStream,
    #[cfg(windows)]
    stream: crate::transport::windows::NamedPipeStream,
    #[cfg(not(any(unix, windows)))]
    _private: (),
}

impl DaemonClient {
    /// Connects to the isolated endpoint in `paths`.
    pub fn connect(paths: &MidwayPaths) -> Result<Self, ServerError> {
        #[cfg(unix)]
        {
            Ok(Self {
                stream: crate::transport::unix::UdsStream::connect(paths)?,
            })
        }
        #[cfg(windows)]
        {
            Ok(Self {
                stream: crate::transport::windows::NamedPipeStream::connect(paths)?,
            })
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = paths;
            Err(ServerError::UnsupportedPlatform)
        }
    }

    /// Sends Hello and returns the decoded reply after checking `request_id`.
    pub fn query_hello(
        &mut self,
        request_id: &str,
        version: u32,
    ) -> Result<DaemonReply, ServerError> {
        self.roundtrip(request_id, &DaemonRequest::Hello { version })
    }

    /// Sends Status as the first frame on this connection.
    pub fn query_status(
        &mut self,
        request_id: &str,
        version: u32,
    ) -> Result<DaemonReply, ServerError> {
        self.roundtrip(request_id, &DaemonRequest::Status { version })
    }

    /// Writes one request frame and reads one reply, including protocol errors.
    pub fn send_raw_request(
        &mut self,
        request_id: &str,
        request: &DaemonRequest,
    ) -> Result<(String, DaemonReply), ServerError> {
        let envelope = IpcEnvelope {
            schema_version: SCHEMA_VERSION.to_owned(),
            request_id: request_id.to_owned(),
            payload: request.clone(),
        };
        let frame = encode_frame(&envelope)?;
        self.write_bytes(&frame)?;
        self.read_reply()
    }

    /// Writes bytes without reading a reply. Used to pause mid-frame.
    pub fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), ServerError> {
        self.write_all(bytes)
            .map_err(|source| ServerError::Io { source })?;
        self.flush().map_err(|source| ServerError::Io { source })?;
        Ok(())
    }

    /// Reads one typed reply frame from this connection.
    pub fn read_reply(&mut self) -> Result<(String, DaemonReply), ServerError> {
        let envelope = decode_frame::<_, DaemonReply>(self)?;
        Ok((envelope.request_id, envelope.payload))
    }

    fn roundtrip(
        &mut self,
        request_id: &str,
        request: &DaemonRequest,
    ) -> Result<DaemonReply, ServerError> {
        let (id, reply) = self.send_raw_request(request_id, request)?;
        if id != request_id {
            return Err(ServerError::Protocol);
        }
        Ok(reply)
    }
}

impl Read for DaemonClient {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        #[cfg(unix)]
        {
            self.stream.read(buffer)
        }
        #[cfg(windows)]
        {
            self.stream.read(buffer)
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = buffer;
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "no local transport",
            ))
        }
    }
}

impl Write for DaemonClient {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        #[cfg(unix)]
        {
            self.stream.write(buffer)
        }
        #[cfg(windows)]
        {
            self.stream.write(buffer)
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = buffer;
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "no local transport",
            ))
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        #[cfg(unix)]
        {
            self.stream.flush()
        }
        #[cfg(windows)]
        {
            self.stream.flush()
        }
        #[cfg(not(any(unix, windows)))]
        {
            Ok(())
        }
    }
}

/// Running accept loop and the workers it has admitted.
#[must_use = "dropping the handle shuts the server down"]
pub struct ServerHandle {
    endpoint: String,
    pid: u32,
    ready: Arc<AtomicBool>,
    ready_pair: Arc<ReadyPair>,
    stopping: Arc<AtomicBool>,
    slots: Arc<SlotGate>,
    workers: Arc<Mutex<Vec<JoinHandle<()>>>>,
    accept: Mutex<Option<JoinHandle<Result<(), ServerError>>>>,
    #[cfg(unix)]
    wake: std::os::unix::net::UnixStream,
    lifecycle: Mutex<Option<crate::lifecycle::InstanceGuard>>,
    #[cfg(unix)]
    active: Arc<ActiveSet<std::os::unix::net::UnixStream>>,
    #[cfg(windows)]
    active: Arc<ActiveSet<Arc<windows_server::PipeHandle>>>,
    #[cfg(windows)]
    stop_event: Arc<std::os::windows::io::OwnedHandle>,
    subscribe: Option<Arc<dyn SubscribeHandler>>,
    on_shutdown: Mutex<Option<LifecycleHook>>,
}

impl ServerHandle {
    /// Endpoint passed to Status replies.
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    /// Process id passed to Status replies.
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// Current readiness flag.
    pub fn is_ready(&self) -> bool {
        self.ready.load(Ordering::Acquire)
    }

    /// Blocks until the accept thread marks itself ready, or until `timeout`.
    pub fn wait_ready(&self, timeout: Duration) -> Result<(), ServerError> {
        if self.ready.load(Ordering::Acquire) {
            return Ok(());
        }
        let guard = lock_mut(&self.ready_pair.0);
        if *guard {
            return Ok(());
        }
        let (guard, _) = match self.ready_pair.1.wait_timeout(guard, timeout) {
            Ok(waited) => waited,
            Err(poisoned) => poisoned.into_inner(),
        };
        if *guard || self.ready.load(Ordering::Acquire) {
            Ok(())
        } else {
            Err(ServerError::NotReady)
        }
    }

    /// Stops admission, wakes blocked I/O, and joins workers.
    pub fn shutdown(&self) -> Result<(), ServerError> {
        let Some(mut guard) = lock_mut(&self.lifecycle).take() else {
            return Ok(());
        };
        self.slots.signal_stop(&self.stopping);
        #[cfg(windows)]
        windows_server::signal_event(&self.stop_event);
        self.cancel_active();
        if let Some(sub) = &self.subscribe {
            sub.on_server_shutdown();
        }
        #[cfg(unix)]
        let _ = self.wake.shutdown(std::net::Shutdown::Both);
        let accept_result = self.join_accept();
        let worker_result = self.join_workers();
        self.ready.store(false, Ordering::Release);
        let cleanup = guard.cleanup();
        drop(guard);
        if let Some(hook) = lock_mut(&self.on_shutdown).take() {
            hook();
        }
        accept_result?;
        worker_result?;
        cleanup?;
        Ok(())
    }

    fn join_accept(&self) -> Result<(), ServerError> {
        let handle = lock_mut(&self.accept).take();
        match handle {
            Some(handle) => match handle.join() {
                Ok(result) => result,
                Err(_) => Err(ServerError::Spawn),
            },
            None => Ok(()),
        }
    }

    fn join_workers(&self) -> Result<(), ServerError> {
        let workers = std::mem::take(&mut *lock_mut(&self.workers));
        let mut result = Ok(());
        for worker in workers {
            if worker.join().is_err() {
                result = Err(ServerError::Spawn);
            }
        }
        result
    }

    fn cancel_active(&self) {
        #[cfg(unix)]
        {
            for stream in self.active.drain_and_close() {
                let _ = stream.shutdown(std::net::Shutdown::Both);
            }
        }
        #[cfg(windows)]
        {
            windows_server::cancel_handles(&self.active.drain_and_close());
        }
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl std::fmt::Debug for ServerHandle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ServerHandle")
            .field("endpoint", &self.endpoint)
            .field("pid", &self.pid)
            .field("ready", &self.is_ready())
            .finish_non_exhaustive()
    }
}

/// Binds the isolated endpoint and starts the blocking accept loop.
pub fn serve(paths: &MidwayPaths, options: ServeOptions) -> Result<ServerHandle, ServerError> {
    #[cfg(unix)]
    {
        unix_server::serve(paths, options)
    }
    #[cfg(windows)]
    {
        windows_server::serve(paths, options)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (paths, options);
        Err(ServerError::UnsupportedPlatform)
    }
}

type ReadyPair = (Mutex<bool>, Condvar);

#[derive(Clone)]
struct WorkerCtx {
    #[cfg(all(test, windows))]
    before_read: Option<LifecycleHook>,
    endpoint: String,
    pid: u32,
    ready: Arc<AtomicBool>,
    stopping: Arc<AtomicBool>,
    log: Option<Arc<RequestLog>>,
    subscribe: Option<Arc<dyn SubscribeHandler>>,
}

struct Launch {
    worker: WorkerCtx,
    ready_pair: Arc<ReadyPair>,
    slots: Arc<SlotGate>,
    workers: Arc<Mutex<Vec<JoinHandle<()>>>>,
    on_ready: Option<LifecycleHook>,
}

struct Built {
    handle: ServerHandle,
    launch: Launch,
}

fn prepare(
    endpoint: String,
    lifecycle: crate::lifecycle::InstanceGuard,
    #[cfg(unix)] wake: std::os::unix::net::UnixStream,
    #[cfg(windows)] stop_event: Arc<std::os::windows::io::OwnedHandle>,
    options: ServeOptions,
) -> Built {
    let ready = Arc::new(AtomicBool::new(false));
    let ready_pair = Arc::new((Mutex::new(false), Condvar::new()));
    let stopping = Arc::new(AtomicBool::new(false));
    let slots = Arc::new(SlotGate::new(WORKER_SLOTS));
    let workers = Arc::new(Mutex::new(Vec::new()));
    let pid = std::process::id();
    let worker = WorkerCtx {
        #[cfg(all(test, windows))]
        before_read: options.before_read,
        endpoint: endpoint.clone(),
        pid,
        ready: Arc::clone(&ready),
        stopping: Arc::clone(&stopping),
        log: options.log,
        subscribe: options.subscribe.clone(),
    };
    let launch = Launch {
        worker,
        ready_pair: Arc::clone(&ready_pair),
        slots: Arc::clone(&slots),
        workers: Arc::clone(&workers),
        on_ready: options.on_ready,
    };
    let handle = ServerHandle {
        endpoint,
        pid,
        ready,
        ready_pair,
        stopping,
        slots,
        workers,
        accept: Mutex::new(None),
        subscribe: options.subscribe,
        lifecycle: Mutex::new(Some(lifecycle)),
        #[cfg(unix)]
        wake,
        #[cfg(windows)]
        stop_event,
        active: Arc::new(ActiveSet::new()),
        on_shutdown: Mutex::new(options.on_shutdown),
    };
    Built { handle, launch }
}

fn begin_loop(launch: &Launch) {
    if let Some(hook) = &launch.on_ready {
        hook();
    }
    mark_ready(&launch.worker.ready, &launch.ready_pair);
}

fn mark_ready(ready: &AtomicBool, pair: &ReadyPair) {
    let mut guard = lock_mut(&pair.0);
    *guard = true;
    ready.store(true, Ordering::Release);
    pair.1.notify_all();
}

fn serve_stream<S>(mut stream: S, ctx: &WorkerCtx)
where
    S: SessionIo + 'static,
{
    loop {
        if ctx.stopping.load(Ordering::Acquire) {
            return;
        }
        let envelope = match decode_frame::<_, DaemonRequest>(&mut stream) {
            Ok(envelope) => envelope,
            Err(_) => return,
        };
        if let Some(log) = &ctx.log {
            log.record(envelope.payload.clone());
        }
        let view = ServerView {
            pid: ctx.pid,
            endpoint: ctx.endpoint.clone(),
            ready: ctx.ready.load(Ordering::Acquire),
        };
        match dispatch_request(&envelope.payload, &view) {
            DispatchDecision::Reply(reply) => {
                if write_reply(&mut stream, &envelope.request_id, &reply).is_err() {
                    return;
                }
            }
            DispatchDecision::Subscribe { since } => {
                if let Some(handler) = ctx.subscribe.clone() {
                    let shutdown = ShutdownWatch {
                        stopping: Arc::clone(&ctx.stopping),
                    };
                    handler.on_subscribe(Box::new(stream), envelope.request_id, since, shutdown);
                }
                return;
            }
        }
    }
}

fn write_reply<W>(writer: &mut W, request_id: &str, reply: &DaemonReply) -> Result<(), ServerError>
where
    W: Write,
{
    let envelope = IpcEnvelope {
        schema_version: SCHEMA_VERSION.to_owned(),
        request_id: request_id.to_owned(),
        payload: reply.clone(),
    };
    let frame = encode_frame(&envelope)?;
    writer
        .write_all(&frame)
        .map_err(|source| ServerError::Io { source })?;
    writer
        .flush()
        .map_err(|source| ServerError::Io { source })?;
    Ok(())
}

fn start_worker<S, T>(
    stream: S,
    launch: &Launch,
    slot: SlotGuard,
    active: &Arc<ActiveSet<T>>,
    cancel: T,
) -> Result<(), ServerError>
where
    S: SessionIo + 'static,
    T: Send + 'static,
{
    let ctx = launch.worker.clone();
    let set = Arc::clone(active);
    // Serialize registration and spawn with drain_and_close. Construct the removal
    // guard inside the worker so a failed spawn never drops it under the set lock.
    if let Some(worker) = active.insert(cancel, |id| {
        thread::Builder::new()
            .name("midway-session".to_owned())
            .spawn(move || {
                let _slot = slot;
                let _guard = ActiveGuard { set, id };
                serve_stream(stream, &ctx);
            })
    })? {
        push_worker(&launch.workers, worker);
    }
    Ok(())
}

fn push_worker(workers: &Mutex<Vec<JoinHandle<()>>>, handle: JoinHandle<()>) {
    let mut guard = lock_mut(workers);
    guard.retain(|worker| !worker.is_finished());
    guard.push(handle);
}

#[cfg(unix)]
fn endpoint_from_path(path: &std::path::Path) -> Result<String, ServerError> {
    path.to_str()
        .map(ToOwned::to_owned)
        .ok_or_else(|| TransportError::unsafe_path("bound endpoint is not valid Unicode").into())
}

fn lock_mut<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => PoisonError::into_inner(poisoned),
    }
}

struct SlotGate {
    available: Mutex<usize>,
    cv: Condvar,
}

impl SlotGate {
    fn new(slots: usize) -> Self {
        Self {
            available: Mutex::new(slots),
            cv: Condvar::new(),
        }
    }

    fn acquire(&self, stopping: &AtomicBool) -> bool {
        let mut guard = lock_mut(&self.available);
        loop {
            if stopping.load(Ordering::Acquire) {
                return false;
            }
            if *guard > 0 {
                *guard -= 1;
                return true;
            }
            guard = match self.cv.wait(guard) {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
        }
    }

    fn release(&self) {
        let mut guard = lock_mut(&self.available);
        *guard = guard.saturating_add(1);
        self.cv.notify_one();
    }

    fn signal_stop(&self, stopping: &AtomicBool) {
        stopping.store(true, Ordering::Release);
        let _guard = lock_mut(&self.available);
        self.cv.notify_all();
    }
}

struct SlotGuard(Arc<SlotGate>);

impl Drop for SlotGuard {
    fn drop(&mut self) {
        self.0.release();
    }
}

struct ActiveSet<T> {
    state: Mutex<ActiveState<T>>,
}

struct ActiveState<T> {
    closed: bool,
    next: u64,
    items: Vec<(u64, T)>,
}

impl<T> ActiveSet<T> {
    fn new() -> Self {
        Self {
            state: Mutex::new(ActiveState {
                closed: false,
                next: 0,
                items: Vec::new(),
            }),
        }
    }

    fn insert(
        &self,
        value: T,
        spawn: impl FnOnce(u64) -> io::Result<JoinHandle<()>>,
    ) -> Result<Option<JoinHandle<()>>, ServerError> {
        let mut state = lock_mut(&self.state);
        if state.closed {
            return Ok(None);
        }
        let id = state.next.checked_add(1).ok_or(ServerError::Spawn)?;
        state.next = id;
        let worker = spawn(id).map_err(|_| ServerError::Spawn)?;
        state.items.push((id, value));
        Ok(Some(worker))
    }

    fn remove(&self, id: u64) {
        lock_mut(&self.state)
            .items
            .retain(|(item_id, _)| *item_id != id);
    }

    fn drain_and_close(&self) -> Vec<T> {
        let mut state = lock_mut(&self.state);
        state.closed = true;
        std::mem::take(&mut state.items)
            .into_iter()
            .map(|(_, value)| value)
            .collect()
    }
}

struct ActiveGuard<T> {
    set: Arc<ActiveSet<T>>,
    id: u64,
}

impl<T> Drop for ActiveGuard<T> {
    fn drop(&mut self) {
        self.set.remove(self.id);
    }
}

#[cfg(unix)]
mod unix_server {
    use std::io;
    use std::os::fd::AsRawFd;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::sync::Arc;
    use std::sync::atomic::Ordering;

    use super::{
        Built, Launch, ServerError, ServerHandle, SlotGuard, begin_loop, endpoint_from_path,
        prepare, start_worker,
    };
    use crate::lifecycle::InstanceGuard;
    use crate::transport::unix::authenticate_peer;

    pub(super) fn serve(
        paths: &midway_core::MidwayPaths,
        options: super::ServeOptions,
    ) -> Result<ServerHandle, ServerError> {
        let mut guard = InstanceGuard::acquire(paths)?;
        let endpoint = endpoint_from_path(guard.endpoint())?;
        let (wake, stop) = UnixStream::pair().map_err(|source| ServerError::Io { source })?;
        let listener = UnixListener::bind(guard.endpoint()).map_err(|source| {
            if source.kind() == io::ErrorKind::AddrInUse {
                super::TransportError::peer_denied("socket endpoint already exists")
            } else {
                super::TransportError::io(source)
            }
        })?;
        guard.secure_bound_socket()?;
        listener
            .set_nonblocking(true)
            .map_err(|source| ServerError::Io { source })?;
        guard.publish()?;
        let Built { handle, launch } = prepare(endpoint, guard, wake, options);
        let active = Arc::clone(&handle.active);
        let thread = std::thread::Builder::new()
            .name("midway-accept".to_owned())
            .spawn(move || accept_loop(listener, stop, launch, active))
            .map_err(|_| ServerError::Spawn)?;
        *super::lock_mut(&handle.accept) = Some(thread);
        Ok(handle)
    }

    fn accept_loop(
        listener: UnixListener,
        stop: UnixStream,
        launch: Launch,
        active: Arc<super::ActiveSet<UnixStream>>,
    ) -> Result<(), ServerError> {
        let mut fds = [listener.as_raw_fd(), stop.as_raw_fd()].map(|fd| libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        });
        begin_loop(&launch);
        while launch.slots.acquire(&launch.worker.stopping) {
            let slot = SlotGuard(Arc::clone(&launch.slots));
            // SAFETY: both descriptors outlive poll and the array holds two writable entries.
            if unsafe { libc::poll(fds.as_mut_ptr(), 2, -1) } < 0 {
                let source = io::Error::last_os_error();
                if source.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(ServerError::Io { source });
            }
            if fds[1].revents != 0 || launch.worker.stopping.load(Ordering::Acquire) {
                break;
            }
            let stream = match listener.accept() {
                Ok((stream, _)) => stream,
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
                    ) =>
                {
                    continue;
                }
                Err(source) => return Err(ServerError::Io { source }),
            };
            if authenticate_peer(&stream).is_err() {
                continue;
            }
            stream
                .set_nonblocking(false)
                .map_err(|source| ServerError::Io { source })?;
            let cancel = stream
                .try_clone()
                .map_err(|source| ServerError::Io { source })?;
            start_worker(stream, &launch, slot, &active, cancel)?;
        }
        Ok(())
    }
}

#[cfg(windows)]
pub(crate) mod windows_server {
    use std::ffi::{OsStr, c_void};
    use std::io::{self, Read, Write};
    use std::mem::size_of;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
    use std::path::Path;
    use std::ptr::{null, null_mut};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use midway_core::MidwayPaths;
    use windows_sys::Win32::Foundation::{
        ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_BROKEN_PIPE, ERROR_IO_PENDING,
        ERROR_NO_DATA, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, ERROR_PIPE_NOT_CONNECTED,
        ERROR_SUCCESS, HANDLE, INVALID_HANDLE_VALUE, LocalFree, WAIT_OBJECT_0,
    };
    use windows_sys::Win32::Security::Authorization::{
        ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
        GetSecurityInfo, SDDL_REVISION_1, SE_KERNEL_OBJECT,
    };
    use windows_sys::Win32::Security::{
        ACCESS_ALLOWED_ACE, ACL, ACL_SIZE_INFORMATION, AclSizeInformation,
        DACL_SECURITY_INFORMATION, EqualSid, GetAce, GetAclInformation, IsValidSid,
        OWNER_SECURITY_INFORMATION, PSID, SECURITY_ATTRIBUTES,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ALL_ACCESS, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, PIPE_ACCESS_DUPLEX,
        ReadFile, WriteFile,
    };
    use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
    use windows_sys::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE,
        PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT,
    };

    use windows_sys::Win32::System::Threading::{
        CreateEventW, INFINITE, ResetEvent, SetEvent, WaitForMultipleObjects,
    };

    use super::{
        ActiveSet, Built, Launch, ServerError, ServerHandle, SessionIo, SlotGuard, WORKER_SLOTS,
        begin_loop, prepare, start_worker,
    };
    use crate::transport::TransportError;
    use crate::transport::windows::{OwnedSid, current_user_sid};

    const LOCAL_PIPE_PREFIX: &str = r"\\.\pipe\";
    const MAX_PIPE_LEAF_UTF16: usize = 240;
    const MAX_PIPE_INSTANCES: usize = WORKER_SLOTS + 1;
    const PIPE_BUFFER_SIZE: u32 = 4096;
    const PIPE_TIMEOUT_MS: u32 = 5000;
    const MAX_SID_STRING_UNITS: usize = 4096;
    const ACCESS_ALLOWED_ACE_TYPE: u8 = 0;

    pub(super) fn serve(
        paths: &MidwayPaths,
        options: super::ServeOptions,
    ) -> Result<ServerHandle, ServerError> {
        let name = validated_pipe_name(&paths.socket_path)?;
        let sid = current_user_sid()?;
        let mut guard = crate::lifecycle::InstanceGuard::acquire(paths)?;
        let listening = create_instance(&name, &sid, true)?;
        guard.publish()?;
        let stop_event = Arc::new(manual_event().map_err(|source| ServerError::Io { source })?);
        let connect_event = manual_event().map_err(|source| ServerError::Io { source })?;
        let Built { handle, launch } = prepare(name, guard, Arc::clone(&stop_event), options);
        let active = Arc::clone(&handle.active);
        let thread = std::thread::Builder::new()
            .name("midway-accept".to_owned())
            .spawn(move || accept_loop(listening, sid, launch, active, stop_event, connect_event))
            .map_err(|_| ServerError::Spawn)?;
        *super::lock_mut(&handle.accept) = Some(thread);
        Ok(handle)
    }

    pub(super) struct PipeHandle {
        handle: OwnedHandle,
    }

    impl Drop for PipeHandle {
        fn drop(&mut self) {
            // SAFETY: this is the last server-side owner of a CreateNamedPipeW handle.
            let _ = unsafe { DisconnectNamedPipe(raw_handle(&self.handle)) };
        }
    }

    fn manual_event() -> io::Result<OwnedHandle> {
        // SAFETY: default security, manual reset, initially clear, unnamed.
        let event = unsafe { CreateEventW(null(), 1, 0, null()) };
        if event.is_null() || event == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: CreateEventW returned a fresh owned event.
        Ok(unsafe { OwnedHandle::from_raw_handle(event as RawHandle) })
    }

    pub(super) fn signal_event(event: &OwnedHandle) {
        // SAFETY: event is a live event created by manual_event with full access.
        let _ = unsafe { SetEvent(raw_handle(event)) };
    }

    pub(super) fn cancel_handles(handles: &[Arc<PipeHandle>]) {
        for pipe in handles {
            // SAFETY: the Arc keeps the pipe alive. Each issuing thread drains its own operation.
            let _ = unsafe { CancelIoEx(raw_handle(&pipe.handle), null()) };
        }
    }

    fn accept_loop(
        mut listening: PipeHandle,
        sid: OwnedSid,
        launch: Launch,
        active: Arc<ActiveSet<Arc<PipeHandle>>>,
        stop_event: Arc<OwnedHandle>,
        connect_event: OwnedHandle,
    ) -> Result<(), ServerError> {
        let ctx = &launch.worker;
        let stop = IoStop {
            stopping: &ctx.stopping,
            stop_event: &stop_event,
            session: None,
        };
        begin_loop(&launch);
        while launch.slots.acquire(&ctx.stopping) {
            let slot = SlotGuard(Arc::clone(&launch.slots));
            if let Err(source) = connect_instance(&listening, &connect_event, &stop) {
                if ctx.stopping.load(Ordering::Acquire) {
                    break;
                }
                return Err(ServerError::Io { source });
            }
            if ctx.stopping.load(Ordering::Acquire) {
                break;
            }
            let next = create_instance(&ctx.endpoint, &sid, false)?;
            let pipe = Arc::new(std::mem::replace(&mut listening, next));
            let stream = PipeByteStream::new(Arc::clone(&pipe), &stop_event, ctx)
                .map_err(|source| ServerError::Io { source })?;
            start_worker(stream, &launch, slot, &active, pipe)?;
        }
        Ok(())
    }

    struct IoStop<'a> {
        stopping: &'a AtomicBool,
        stop_event: &'a OwnedHandle,
        session: Option<(&'a AtomicBool, &'a OwnedHandle)>,
    }

    impl IoStop<'_> {
        fn is_stopped(&self) -> bool {
            self.stopping.load(Ordering::Acquire)
                || self
                    .session
                    .is_some_and(|(flag, _)| flag.load(Ordering::Acquire))
        }
    }

    fn overlapped(
        pipe: &PipeHandle,
        event: &OwnedHandle,
        stop: &IoStop<'_>,
        issue: impl FnOnce(HANDLE, *mut OVERLAPPED) -> i32,
    ) -> io::Result<u32> {
        if stop.is_stopped() {
            // read_exact and write_all retry Interrupted. Once stopped every retry is terminal.
            return Err(io::ErrorKind::ConnectionAborted.into());
        }
        let h = raw_handle(&pipe.handle);
        let op_event = raw_handle(event);
        // SAFETY: this event belongs exclusively to this reader, writer or listener.
        if unsafe { ResetEvent(op_event) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut ov = OVERLAPPED {
            hEvent: op_event,
            ..Default::default()
        };
        let mut transferred = 0;
        if issue(h, &raw mut ov) == 0 {
            let error = io::Error::last_os_error();
            if !error_is(&error, &[ERROR_IO_PENDING]) {
                return Err(error);
            }
            // Lowest index wins ties. Stop events are sticky and precede completion.
            let stop_event = raw_handle(stop.stop_event);
            let handles: &[HANDLE] = match stop.session {
                Some((_, cancel)) => &[stop_event, raw_handle(cancel), op_event],
                None => &[stop_event, op_event],
            };
            let count = handles.len() as u32;
            // SAFETY: the slice contains two or three distinct live events for the entire wait.
            let result = unsafe { WaitForMultipleObjects(count, handles.as_ptr(), 0, INFINITE) };
            if result != WAIT_OBJECT_0 + count - 1 {
                // SAFETY: cancellation races with completion. Wait for a terminal result
                // before either ov or the caller's borrowed buffer can go out of scope.
                unsafe {
                    CancelIoEx(h, &raw mut ov);
                    GetOverlappedResult(h, &raw mut ov, &mut transferred, 1);
                }
                return Err(io::ErrorKind::Interrupted.into());
            }
        }
        // SAFETY: same live handle, OVERLAPPED and buffer used for submission.
        if unsafe { GetOverlappedResult(h, &raw mut ov, &mut transferred, 1) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(transferred)
    }

    fn connect_instance(
        pipe: &PipeHandle,
        event: &OwnedHandle,
        stop: &IoStop<'_>,
    ) -> io::Result<()> {
        match overlapped(pipe, event, stop, |h, ov| {
            // SAFETY: the listener owns the overlapped server pipe and the helper drains ov.
            unsafe { ConnectNamedPipe(h, ov) }
        }) {
            Ok(_) => Ok(()),
            Err(error) if error_is(&error, &[ERROR_PIPE_CONNECTED]) => Ok(()),
            Err(error) => Err(error),
        }
    }

    #[derive(Clone)]
    struct PipeSession {
        pipe: Arc<PipeHandle>,
        stop_event: Arc<OwnedHandle>,
        cancel_event: Arc<OwnedHandle>,
        stopping: Arc<AtomicBool>,
        cancelled: Arc<AtomicBool>,
        #[cfg(test)]
        before_read: Option<super::LifecycleHook>,
    }

    impl PipeSession {
        fn stop(&self) -> IoStop<'_> {
            IoStop {
                stopping: &self.stopping,
                stop_event: &self.stop_event,
                session: Some((&self.cancelled, &self.cancel_event)),
            }
        }
    }

    struct PipeReader {
        session: PipeSession,
        read_event: OwnedHandle,
    }

    fn read_overlapped(
        session: &PipeSession,
        event: &OwnedHandle,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        let requested = u32::try_from(buffer.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "read buffer exceeds u32"))?;
        let result = overlapped(&session.pipe, event, &session.stop(), |h, ov| {
            #[cfg(test)]
            if let Some(hook) = &session.before_read {
                hook();
            }
            // SAFETY: the writable buffer stays borrowed until overlapped drains the read.
            unsafe { ReadFile(h, buffer.as_mut_ptr(), requested, null_mut(), ov) }
        });
        match result {
            Ok(count) => Ok(count as usize),
            Err(error)
                if error_is(
                    &error,
                    &[ERROR_BROKEN_PIPE, ERROR_NO_DATA, ERROR_PIPE_NOT_CONNECTED],
                ) =>
            {
                Ok(0)
            }
            Err(error) => Err(error),
        }
    }

    impl Read for PipeReader {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            read_overlapped(&self.session, &self.read_event, buffer)
        }
    }

    struct PipeByteStream {
        reader: PipeReader,
        write_event: OwnedHandle,
    }

    impl PipeByteStream {
        fn new(
            pipe: Arc<PipeHandle>,
            stop_event: &Arc<OwnedHandle>,
            ctx: &super::WorkerCtx,
        ) -> io::Result<Self> {
            let session = PipeSession {
                pipe,
                stop_event: Arc::clone(stop_event),
                cancel_event: Arc::new(manual_event()?),
                stopping: Arc::clone(&ctx.stopping),
                cancelled: Arc::new(AtomicBool::new(false)),
                #[cfg(test)]
                before_read: ctx.before_read.clone(),
            };
            Ok(Self {
                reader: PipeReader {
                    session,
                    read_event: manual_event()?,
                },
                write_event: manual_event()?,
            })
        }
    }

    impl SessionIo for PipeByteStream {
        fn try_clone_reader(&self) -> io::Result<Box<dyn Read + Send>> {
            Ok(Box::new(PipeReader {
                session: self.reader.session.clone(),
                read_event: manual_event()?,
            }))
        }

        fn shutdown_io(&self) {
            let session = &self.reader.session;
            session.cancelled.store(true, Ordering::Release);
            signal_event(&session.cancel_event);
        }
    }

    impl Read for PipeByteStream {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            self.reader.read(buffer)
        }
    }

    fn write_overlapped(
        session: &PipeSession,
        event: &OwnedHandle,
        buffer: &[u8],
    ) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        let requested = u32::try_from(buffer.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "write buffer exceeds u32"))?;
        overlapped(&session.pipe, event, &session.stop(), |h, ov| {
            // SAFETY: the readable buffer stays borrowed until overlapped drains the write.
            unsafe { WriteFile(h, buffer.as_ptr(), requested, null_mut(), ov) }
        })
        .map(|count| count as usize)
    }

    impl Write for PipeByteStream {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            write_overlapped(&self.reader.session, &self.write_event, buffer)
        }

        fn flush(&mut self) -> io::Result<()> {
            // WriteFile has already handed the bytes to the kernel. Waiting for the peer
            // to consume them would keep shutdown blocked on an unresponsive client.
            if self.reader.session.stop().is_stopped() {
                return Err(io::ErrorKind::Interrupted.into());
            }
            Ok(())
        }
    }

    fn create_instance(
        name: &str,
        current: &OwnedSid,
        first: bool,
    ) -> Result<PipeHandle, ServerError> {
        let instances = u32::try_from(MAX_PIPE_INSTANCES)
            .map_err(|_| TransportError::peer_denied("worker slot count exceeds u32"))?;
        let descriptor = owner_only_security_descriptor(current)?;
        let wide_name = wide_nul(name);
        let mut attributes = SECURITY_ATTRIBUTES {
            nLength: checked_u32(size_of::<SECURITY_ATTRIBUTES>())?,
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: 0,
        };
        let open_mode = PIPE_ACCESS_DUPLEX
            | FILE_FLAG_OVERLAPPED
            | if first {
                FILE_FLAG_FIRST_PIPE_INSTANCE
            } else {
                0
            };
        // SAFETY: `wide_name` is NUL-terminated and `attributes` outlives this call.
        // The descriptor allocation stays alive until this function returns.
        let raw = unsafe {
            CreateNamedPipeW(
                wide_name.as_ptr(),
                open_mode,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                instances,
                PIPE_BUFFER_SIZE,
                PIPE_BUFFER_SIZE,
                PIPE_TIMEOUT_MS,
                &raw mut attributes,
            )
        };
        if raw == INVALID_HANDLE_VALUE || raw.is_null() {
            let source = io::Error::last_os_error();
            if error_is(
                &source,
                &[ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_PIPE_BUSY],
            ) {
                return Err(TransportError::peer_denied_io(
                    "named pipe already exists or access was denied",
                    source,
                )
                .into());
            }
            return Err(TransportError::io(source).into());
        }
        // SAFETY: CreateNamedPipeW returned a fresh owned server handle.
        let handle = unsafe { OwnedHandle::from_raw_handle(raw as RawHandle) };
        let pipe = PipeHandle { handle };
        verify_owner_and_dacl(&pipe.handle, current, SE_KERNEL_OBJECT)?;
        Ok(pipe)
    }

    pub(crate) fn verify_owner_and_dacl(
        handle: &impl AsRawHandle,
        current: &OwnedSid,
        object_type: windows_sys::Win32::Security::Authorization::SE_OBJECT_TYPE,
    ) -> Result<(), ServerError> {
        let security = inspect_security(handle, object_type)?;
        validate_sid(security.owner)?;
        if !sids_equal(security.owner, current.as_psid()) {
            return Err(TransportError::peer_denied(
                "named pipe owner differs from the current token user",
            )
            .into());
        }
        if security.dacl.is_null() {
            return Err(TransportError::peer_denied("named pipe has a null DACL").into());
        }
        let mut information = ACL_SIZE_INFORMATION::default();
        // SAFETY: `dacl` and `information` are valid for this call and the descriptor owns them.
        let info_result = unsafe {
            GetAclInformation(
                security.dacl,
                (&raw mut information).cast::<c_void>(),
                checked_u32(size_of::<ACL_SIZE_INFORMATION>())?,
                AclSizeInformation,
            )
        };
        if info_result == 0 {
            return Err(TransportError::peer_denied_io(
                "GetAclInformation failed",
                io::Error::last_os_error(),
            )
            .into());
        }
        if information.AceCount != 1 {
            return Err(TransportError::peer_denied(
                "named pipe DACL does not contain exactly one ACE",
            )
            .into());
        }
        let mut ace_pointer = null_mut::<c_void>();
        // SAFETY: the DACL contains the ACE index just counted.
        let ace_result = unsafe { GetAce(security.dacl, 0, &raw mut ace_pointer) };
        if ace_result == 0 {
            return Err(TransportError::peer_denied_io(
                "GetAce failed",
                io::Error::last_os_error(),
            )
            .into());
        }
        if ace_pointer.is_null() {
            return Err(TransportError::peer_denied("GetAce returned null").into());
        }
        // SAFETY: GetAce returned a non-null ACE. The SID starts at SidStart.
        let ace = unsafe { &*ace_pointer.cast::<ACCESS_ALLOWED_ACE>() };
        let ace_sid = (&raw const ace.SidStart).cast_mut().cast::<c_void>();
        if ace.Header.AceType != ACCESS_ALLOWED_ACE_TYPE
            || ace.Header.AceFlags != 0
            || ace.Mask != FILE_ALL_ACCESS
            || !sids_equal(ace_sid, security.owner)
        {
            return Err(TransportError::peer_denied(
                "named pipe DACL is not the protected owner-only FA grant",
            )
            .into());
        }
        Ok(())
    }

    struct Inspected {
        _descriptor: LocalAllocation,
        owner: PSID,
        dacl: *mut ACL,
    }

    fn inspect_security(
        handle: &impl AsRawHandle,
        object_type: windows_sys::Win32::Security::Authorization::SE_OBJECT_TYPE,
    ) -> Result<Inspected, ServerError> {
        let mut owner = null_mut::<c_void>();
        let mut dacl = null_mut::<ACL>();
        let mut descriptor = null_mut::<c_void>();
        // SAFETY: output pointers are live locals. The descriptor is freed by LocalAllocation.
        let result = unsafe {
            GetSecurityInfo(
                handle.as_raw_handle(),
                object_type,
                OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
                &raw mut owner,
                null_mut(),
                &raw mut dacl,
                null_mut(),
                &raw mut descriptor,
            )
        };
        if result != ERROR_SUCCESS {
            return Err(TransportError::peer_denied_io(
                "GetSecurityInfo failed",
                io::Error::from_raw_os_error(win32_code(result)),
            )
            .into());
        }
        if owner.is_null() || dacl.is_null() || descriptor.is_null() {
            if !descriptor.is_null() {
                // SAFETY: GetSecurityInfo allocated this descriptor and asked the caller to free it.
                let _ = unsafe { LocalFree(descriptor) };
            }
            return Err(TransportError::peer_denied(
                "GetSecurityInfo returned incomplete security data",
            )
            .into());
        }
        Ok(Inspected {
            _descriptor: LocalAllocation(descriptor),
            owner,
            dacl,
        })
    }

    pub(crate) struct LocalAllocation(pub(crate) *mut c_void);

    impl Drop for LocalAllocation {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: the pointer came from a Win32 allocator that pairs with LocalFree.
                let _ = unsafe { LocalFree(self.0) };
                self.0 = null_mut();
            }
        }
    }

    pub(crate) fn owner_only_security_descriptor(
        current: &OwnedSid,
    ) -> Result<LocalAllocation, ServerError> {
        let sid_string = sid_to_string(current)?;
        let sddl = format!("O:{sid_string}D:P(A;;FA;;;{sid_string})");
        let wide_sddl = wide_nul(&sddl);
        let mut descriptor = null_mut::<c_void>();
        // SAFETY: `wide_sddl` is NUL-terminated. The result is owned by LocalAllocation.
        let result = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                wide_sddl.as_ptr(),
                SDDL_REVISION_1,
                &raw mut descriptor,
                null_mut(),
            )
        };
        if result == 0 {
            return Err(TransportError::peer_denied_io(
                "owner-only SDDL conversion failed",
                io::Error::last_os_error(),
            )
            .into());
        }
        if descriptor.is_null() {
            return Err(
                TransportError::peer_denied("owner-only SDDL conversion returned null").into(),
            );
        }
        Ok(LocalAllocation(descriptor))
    }

    pub(crate) fn sid_to_string(sid: &OwnedSid) -> Result<String, ServerError> {
        validate_sid(sid.as_psid())?;
        let mut raw_string = null_mut::<u16>();
        // SAFETY: `raw_string` is an output pointer. LocalAllocation frees it.
        let result = unsafe { ConvertSidToStringSidW(sid.as_psid(), &raw mut raw_string) };
        if result == 0 {
            return Err(TransportError::peer_denied_io(
                "ConvertSidToStringSidW failed",
                io::Error::last_os_error(),
            )
            .into());
        }
        if raw_string.is_null() {
            return Err(TransportError::peer_denied("ConvertSidToStringSidW returned null").into());
        }
        let allocation = LocalAllocation(raw_string.cast::<c_void>());
        let mut length = 0_usize;
        while length < MAX_SID_STRING_UNITS {
            // SAFETY: `raw_string` is readable until the NUL, bounded by MAX_SID_STRING_UNITS.
            if unsafe { *raw_string.add(length) } == 0 {
                let units = unsafe { std::slice::from_raw_parts(raw_string, length) };
                return String::from_utf16(units).map_err(|_| {
                    TransportError::peer_denied("converted SID string is invalid UTF-16").into()
                });
            }
            length += 1;
        }
        drop(allocation);
        Err(TransportError::peer_denied("converted SID string exceeds its bound").into())
    }

    fn validated_pipe_name(path: &Path) -> Result<String, ServerError> {
        let text = path
            .to_str()
            .ok_or_else(|| TransportError::unsafe_path("named pipe path is not valid Unicode"))?;
        let leaf = text.strip_prefix(LOCAL_PIPE_PREFIX).ok_or_else(|| {
            TransportError::unsafe_path("named pipe path lacks the exact local device prefix")
        })?;
        if leaf.is_empty()
            || leaf.encode_utf16().count() > MAX_PIPE_LEAF_UTF16
            || leaf.contains(['\\', '/', '\0'])
            || leaf.contains("..")
            || leaf.trim() != leaf
        {
            return Err(TransportError::unsafe_path(
                "named pipe leaf is empty, remote, overlong, or malformed",
            )
            .into());
        }
        Ok(text.to_owned())
    }

    fn validate_sid(sid: PSID) -> Result<(), ServerError> {
        // SAFETY: a null SID is rejected before IsValidSid. A non-null SID is only queried.
        if sid.is_null() || unsafe { IsValidSid(sid) } == 0 {
            return Err(TransportError::peer_denied("invalid native SID").into());
        }
        Ok(())
    }

    fn sids_equal(left: PSID, right: PSID) -> bool {
        if left.is_null() || right.is_null() {
            return false;
        }
        // SAFETY: both pointers were rejected when null and refer to SID storage.
        unsafe { EqualSid(left, right) != 0 }
    }

    fn checked_u32(value: usize) -> Result<u32, ServerError> {
        u32::try_from(value).map_err(|_| {
            TransportError::peer_denied("native security structure size exceeds u32").into()
        })
    }

    fn wide_nul(text: &str) -> Vec<u16> {
        OsStr::new(text)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    fn error_is(error: &io::Error, codes: &[u32]) -> bool {
        error
            .raw_os_error()
            .is_some_and(|actual| codes.iter().any(|code| win32_code(*code) == actual))
    }

    fn win32_code(code: u32) -> i32 {
        i32::try_from(code).unwrap_or(i32::MAX)
    }

    fn raw_handle(handle: &OwnedHandle) -> HANDLE {
        handle.as_raw_handle() as HANDLE
    }
}

#[cfg(test)]
#[cfg(windows)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use tempfile::TempDir;

    const DEADLINE: Duration = Duration::from_secs(5);

    struct AfterCancel(mpsc::Sender<()>);

    impl SubscribeHandler for AfterCancel {
        fn on_server_shutdown(&self) {
            self.0.send(()).expect("notify test after cancel_active");
        }

        fn on_subscribe(&self, _: Box<dyn SessionIo>, _: String, _: Option<u64>, _: ShutdownWatch) {
            panic!("unexpected subscription on silent client");
        }
    }

    #[test]
    fn shutdown_before_read_submission() {
        let (checked_tx, checked_rx) = mpsc::channel();
        let (resume_tx, resume_rx) = mpsc::channel();
        let resume_rx = Mutex::new(resume_rx);
        let (cancel_tx, cancel_rx) = mpsc::channel();
        let mut options =
            ServeOptions::new().with_subscribe_handler(Arc::new(AfterCancel(cancel_tx)));
        options.before_read = Some(Arc::new(move || {
            checked_tx.send(()).expect("notify test before ReadFile");
            lock_mut(&resume_rx)
                .recv_timeout(DEADLINE)
                .expect("release worker into ReadFile");
        }));
        let temp = TempDir::new().expect("create isolated home");
        let paths = MidwayPaths::isolated_for_test(temp.path(), "fb12-shutdown-race")
            .expect("isolated paths");
        let server = serve(&paths, options).expect("start server");
        server.wait_ready(DEADLINE).expect("daemon ready");
        let client = DaemonClient::connect(&paths).expect("connect silent client");
        checked_rx
            .recv_timeout(DEADLINE)
            .expect("worker passed the stop check");

        let (done_tx, done_rx) = mpsc::channel();
        let shutdown = thread::spawn(move || {
            let _ = done_tx.send(server.shutdown());
        });
        cancel_rx
            .recv_timeout(DEADLINE)
            .expect("shutdown signaled stop and cancelled active handles");
        resume_tx.send(()).expect("submit the late read");
        done_rx
            .recv_timeout(DEADLINE)
            .expect("late read must not hang shutdown")
            .expect("join the worker");
        shutdown.join().expect("join shutdown thread");
        drop(client);
    }
}
