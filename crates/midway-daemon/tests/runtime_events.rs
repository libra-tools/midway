use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use midway_core::{MidwayPaths, REDACTED_MARKER, RedactedString, SCHEMA_VERSION};
use midway_daemon::{
    DaemonClient, DaemonRequest, EventBroker, EventFrame, ServeOptions, ServerHandle, serve,
};
use midway_ipc::{IpcEnvelope, decode_frame, encode_frame};
use midway_runtime::{
    CancelFlag, FakeRuntime, LifecycleError, RuntimeCapability, RuntimeCaps, RuntimeEventError,
    RuntimeEventName, RuntimeEventSink, emit_named,
};
use tempfile::TempDir;

const DEADLINE: Duration = Duration::from_secs(4);

fn within(timeout: Duration, run: impl FnOnce() + Send + 'static) {
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        run();
        tx.send(()).expect("test still waiting");
    });
    if let Err(mpsc::RecvTimeoutError::Timeout) = rx.recv_timeout(timeout) {
        panic!("runtime event scenario exceeded {timeout:?}");
    }
    worker.join().expect("runtime event scenario completed");
}

fn start(broker: Arc<EventBroker>) -> (TempDir, MidwayPaths, ServerHandle) {
    let temp = TempDir::new().expect("private daemon directory");
    let id = temp
        .path()
        .file_name()
        .expect("temporary directory name")
        .to_str()
        .expect("UTF-8 temporary directory name");
    let paths = MidwayPaths::isolated_for_test(temp.path(), id).expect("isolated paths");
    let server = serve(&paths, ServeOptions::new().with_subscribe_handler(broker)).expect("serve");
    server.wait_ready(DEADLINE).expect("server ready");
    (temp, paths, server)
}

struct BrokerSink<'a> {
    broker: &'a EventBroker,
}

impl RuntimeEventSink for BrokerSink<'_> {
    fn emit(&mut self, name: RuntimeEventName) {
        self.broker
            .publish(name.as_str(), RedactedString::new("container-secret-id"))
            .expect("publish lifecycle event");
    }
}

struct Stream {
    client: DaemonClient,
    id: &'static str,
}

impl Stream {
    fn open(paths: &MidwayPaths, id: &'static str, since: Option<u64>) -> Self {
        let mut client = DaemonClient::connect(paths).expect("connect subscriber");
        let frame = encode_frame(&IpcEnvelope {
            schema_version: SCHEMA_VERSION.to_owned(),
            request_id: id.to_owned(),
            payload: DaemonRequest::SubscribeEvents { version: 1, since },
        })
        .expect("encode subscription");
        client.write_bytes(&frame).expect("send subscription");
        let mut stream = Self { client, id };
        assert_eq!(
            stream.read(),
            EventFrame::Subscribed {
                protocol_version: 1
            }
        );
        stream
    }

    fn read(&mut self) -> EventFrame {
        let frame: IpcEnvelope<EventFrame> =
            decode_frame(&mut self.client).expect("complete event frame");
        assert_eq!(frame.schema_version, SCHEMA_VERSION);
        assert_eq!(frame.request_id, self.id);
        frame.payload
    }

    fn expect_event(&mut self, seq: u64, name: &str) {
        assert_eq!(
            self.read(),
            EventFrame::Event {
                seq,
                name: name.to_owned(),
                detail: REDACTED_MARKER.to_owned(),
            }
        );
    }
}

#[test]
fn lifecycle_events_replay_closed_names_with_redacted_detail() {
    within(DEADLINE, || {
        let broker = Arc::new(EventBroker::new());
        let mut sink = BrokerSink { broker: &broker };
        let mut runtime = FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Containers));
        let id = runtime
            .create_with_sink("web", CancelFlag::proceed(), &mut sink)
            .expect("create container");
        runtime
            .start_with_sink(id, &mut sink)
            .expect("start container");
        runtime
            .stop_with_sink(id, &mut sink)
            .expect("stop container");
        runtime
            .delete_with_sink(id, &mut sink)
            .expect("delete container");
        assert_eq!(broker.retained_len(), 4);

        let (_temp, paths, _server) = start(broker);
        let mut replay = Stream::open(&paths, "lifecycle-replay", Some(0));
        for (index, name) in [
            "runtime.container.created",
            "runtime.container.started",
            "runtime.container.stopped",
            "runtime.container.deleted",
        ]
        .into_iter()
        .enumerate()
        {
            replay.expect_event(index as u64 + 1, name);
        }
    });
}

#[test]
fn cancelled_create_does_not_publish_event() {
    within(DEADLINE, || {
        let broker = Arc::new(EventBroker::new());
        let mut sink = BrokerSink { broker: &broker };
        let mut runtime = FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Containers));
        let error = runtime
            .create_with_sink("web", CancelFlag::cancelled(), &mut sink)
            .expect_err("cancelled create must fail");
        assert!(matches!(error, LifecycleError::Cancelled));
        assert_eq!(error.midway_error().details().code, "MW-RT-004");
        assert_eq!(broker.retained_len(), 0);

        let (_temp, paths, _server) = start(broker.clone());
        let replay = Stream::open(&paths, "cancelled-create", Some(0));
        drop(replay);
        assert_eq!(
            broker
                .publish(
                    "runtime.container.created",
                    RedactedString::new("after-cancel"),
                )
                .expect("publish"),
            1
        );
    });
}

#[test]
fn unknown_event_name_returns_mw_rt_012_without_publishing() {
    let broker = EventBroker::new();
    let mut sink = BrokerSink { broker: &broker };
    let error = emit_named(&mut sink, "runtime.container.unknown")
        .expect_err("unknown event name must fail");
    assert!(matches!(error, RuntimeEventError::UnknownEventName));
    let midway_error = error.midway_error();
    assert_eq!(midway_error.details().code, "MW-RT-012");
    assert_eq!(midway_error.details().exit_code, 30);
    assert!(!midway_error.details().retryable);
    assert_eq!(broker.retained_len(), 0);
}
