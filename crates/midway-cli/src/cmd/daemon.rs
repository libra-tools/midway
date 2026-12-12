//! `midway daemon serve` foreground lifecycle.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use clap::Args;
use midway_core::config::load_toml;
use midway_core::{Envelope, ErrorCode, MidwayError, MidwayPaths};
use midway_daemon::{
    EventBroker, MAX_PROTOCOL_VERSION, ServeOptions, ServerHandle, serve as start_server,
};
use serde::Serialize;

/// How long the accept loop may take to publish readiness.
const READY_TIMEOUT: Duration = Duration::from_secs(10);

/// Arguments for `midway daemon serve`.
#[derive(Debug, Args)]
pub(crate) struct ServeArgs {
    /// Run in the foreground. This is the default and is accepted for service managers.
    #[arg(long)]
    foreground: bool,

    /// Configuration file that overrides `MIDWAY_CONFIG_PATH` for this invocation.
    #[arg(long, value_name = "PATH")]
    config: Option<PathBuf>,
}

#[derive(Debug, Serialize)]
struct ReadyData {
    protocol_version: u32,
    pid: u32,
    endpoint: String,
    ready: bool,
}

/// Idempotent shutdown flag waited on with a condition variable.
struct ShutdownGate {
    pair: Arc<(Mutex<bool>, Condvar)>,
}

impl ShutdownGate {
    /// Installs one Ctrl-C / SIGTERM / console-break callback before the listener is announced.
    fn install() -> Result<Self, MidwayError> {
        let pair = Arc::new((Mutex::new(false), Condvar::new()));
        let registered = Arc::clone(&pair);
        ctrlc::set_handler(move || signal_stop(&registered)).map_err(|_| {
            MidwayError::new(
                ErrorCode::Internal,
                "Failed to install the shutdown handler",
            )
        })?;
        Ok(Self { pair })
    }

    fn is_requested(&self) -> bool {
        *lock_flag(&self.pair.0)
    }

    fn wait(&self) {
        let mut guard = lock_flag(&self.pair.0);
        while !*guard {
            guard = self
                .pair
                .1
                .wait(guard)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// Validates isolation and TOML, binds the daemon, then blocks until shutdown.
pub(crate) fn run(json: bool, args: ServeArgs) -> Result<(), MidwayError> {
    // Foreground is the only mode. The flag is explicit for service managers.
    let _foreground = args.foreground;
    let paths = validated_paths(args.config.as_deref())?;
    let gate = ShutdownGate::install()?;
    if gate.is_requested() {
        return Ok(());
    }

    let broker = Arc::new(EventBroker::new());
    let handle = start_server(&paths, ServeOptions::new().with_subscribe_handler(broker))?;
    if gate.is_requested() {
        return release(handle);
    }
    if let Err(err) = handle.wait_ready(READY_TIMEOUT) {
        let _ = handle.shutdown();
        return Err(MidwayError::from(err));
    }
    if gate.is_requested() || !handle.is_ready() {
        let cancelled = gate.is_requested();
        release(handle)?;
        if cancelled {
            return Ok(());
        }
        return Err(MidwayError::new(
            ErrorCode::Internal,
            "Daemon was not ready",
        ));
    }

    let line = ready_line(json, handle.pid(), handle.endpoint())?;
    if let Err(err) = write_flushed_line(&line) {
        let _ = handle.shutdown();
        return Err(err);
    }
    if gate.is_requested() {
        return release(handle);
    }
    gate.wait();
    release(handle)
}

/// Resolves paths and loads TOML before any endpoint or PID record is created.
fn validated_paths(config: Option<&Path>) -> Result<MidwayPaths, MidwayError> {
    let mut paths = MidwayPaths::from_env()?;
    if let Some(config) = config {
        paths.config_path = config.to_path_buf();
    }
    let _inside_home = paths.ensure_isolated_config_path()?;
    load_toml(&paths.config_path)?;
    Ok(paths)
}

fn ready_line(json: bool, pid: u32, endpoint: &str) -> Result<String, MidwayError> {
    if json {
        let envelope = Envelope::ok(ReadyData {
            protocol_version: MAX_PROTOCOL_VERSION,
            pid,
            endpoint: endpoint.to_owned(),
            ready: true,
        });
        serde_json::to_string(&envelope).map_err(|err| {
            MidwayError::new(
                ErrorCode::Internal,
                format!("failed to serialize ready envelope: {err}"),
            )
        })
    } else {
        Ok(format!("ready pid={pid} endpoint={endpoint}"))
    }
}

fn write_flushed_line(line: &str) -> Result<(), MidwayError> {
    let mut stdout = std::io::stdout().lock();
    writeln!(stdout, "{line}")
        .and_then(|()| stdout.flush())
        .map_err(|err| {
            MidwayError::new(
                ErrorCode::Internal,
                format!("failed to write CLI output to stdout: {err}"),
            )
        })
}

fn release(handle: ServerHandle) -> Result<(), MidwayError> {
    handle.shutdown().map_err(MidwayError::from)
}

fn signal_stop(pair: &Arc<(Mutex<bool>, Condvar)>) {
    let mut guard = lock_flag(&pair.0);
    *guard = true;
    pair.1.notify_all();
}

fn lock_flag(mutex: &Mutex<bool>) -> MutexGuard<'_, bool> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
