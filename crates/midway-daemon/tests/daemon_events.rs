use std::io::{self, Read, Write};
use std::sync::{Arc, Barrier, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use midway_core::{MidwayPaths, REDACTED_MARKER, RedactedString, SCHEMA_VERSION};
use midway_daemon::{
    DaemonClient, DaemonReply, DaemonRequest, EVENT_RING_CAPACITY, EventBroker, EventFrame,
    PublishError, ServeOptions, ServerHandle, SessionIo, ShutdownWatch, SubscribeHandler, serve,
};
use midway_ipc::{IpcEnvelope, decode_frame, encode_frame};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tempfile::TempDir;

const DEADLINE: Duration = Duration::from_secs(4);

fn within(timeout: Duration, run: impl FnOnce() + Send + 'static) {
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        run();
        tx.send(()).expect("test still waiting");
    });
    if let Err(mpsc::RecvTimeoutError::Timeout) = rx.recv_timeout(timeout) {
        panic!("event scenario exceeded {timeout:?}");
    }
    worker.join().expect("event scenario completed");
}

fn start(handler: Arc<dyn SubscribeHandler>) -> (TempDir, MidwayPaths, ServerHandle) {
    let temp = TempDir::new().expect("private daemon directory");
    let id = temp.path().file_name().unwrap().to_str().unwrap();
    let paths = MidwayPaths::isolated_for_test(temp.path(), id).expect("isolated paths");
    let server = serve(&paths, ServeOptions::new().with_subscribe_handler(handler)).expect("serve");
    server.wait_ready(DEADLINE).expect("server ready");
    (temp, paths, server)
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
            stream.read::<Value>(),
            json!({"kind": "Subscribed", "protocol_version": 1})
        );
        stream
    }

    fn read<T: DeserializeOwned>(&mut self) -> T {
        let frame: IpcEnvelope<T> = decode_frame(&mut self.client).expect("complete stream frame");
        assert_eq!(frame.schema_version, "1");
        assert_eq!(frame.request_id, self.id);
        frame.payload
    }

    fn expect_event(&mut self, seq: u64, name: &str) {
        assert_eq!(
            self.read::<EventFrame>(),
            EventFrame::Event {
                seq,
                name: name.to_owned(),
                detail: REDACTED_MARKER.to_owned(),
            }
        );
    }
}

fn publish(broker: &EventBroker, name: &str) -> u64 {
    broker
        .publish(name, RedactedString::from("private"))
        .expect("publish")
}

#[test]
fn subscribe() {
    within(DEADLINE, || {
        let broker = Arc::new(EventBroker::new());
        let (_temp, paths, server) = start(broker.clone());
        let mut rejected = DaemonClient::connect(&paths).expect("connect version 0");
        let (id, reply) = rejected
            .send_raw_request(
                "bad-version",
                &DaemonRequest::SubscribeEvents {
                    version: 0,
                    since: None,
                },
            )
            .expect("version reply");
        assert_eq!(id, "bad-version");
        assert_eq!(
            reply,
            DaemonReply::Unsupported {
                code: "MW-IPC-001".into(),
                min: 1,
                max: 1
            }
        );
        assert_eq!(broker.subscriber_count(), 0);

        publish(&broker, "prior");
        let mut live = Stream::open(&paths, "live", None);
        assert_eq!(broker.subscriber_count(), 1);
        let sentinel = "fb32-secret-sentinel";
        assert_eq!(
            broker.publish("started", RedactedString::from(sentinel)),
            Ok(2)
        );
        let payload: Value = live.read();
        assert!(!payload.to_string().contains(sentinel));
        assert_eq!(
            payload,
            json!({"kind":"Event", "seq":2, "name":"started", "detail":"[REDACTED]"})
        );

        server.shutdown().expect("shutdown wakes idle subscription");
        assert_eq!(broker.subscriber_count(), 0);
        assert_eq!(
            broker.publish("late", "secret".into()),
            Err(PublishError::Closed)
        );
    });
}

#[test]
fn ordered() {
    within(DEADLINE, || {
        let broker = Arc::new(EventBroker::new());
        let (_temp, paths, _server) = start(broker.clone());
        let mut first = Stream::open(&paths, "first", None);
        let mut second = Stream::open(&paths, "second", None);
        let mut future = Stream::open(&paths, "future", Some(63));
        let barrier = Barrier::new(2);
        let produce = |label: &str| {
            barrier.wait();
            (0..32)
                .map(|i| {
                    let name = format!("{label}-{i}");
                    (publish(&broker, &name), name)
                })
                .collect::<Vec<_>>()
        };
        let mut events = thread::scope(|scope| {
            let other = scope.spawn(|| produce("a"));
            let mut events = produce("b");
            events.extend(other.join().expect("publisher finished"));
            events
        });
        events.sort_by_key(|(seq, _)| *seq);
        for (i, (seq, name)) in events.iter().enumerate() {
            assert_eq!(*seq, i as u64 + 1);
            first.expect_event(*seq, name);
            second.expect_event(*seq, name);
        }
        future.expect_event(64, &events[63].1);
        let mut replay = Stream::open(&paths, "replay", Some(31));
        for (seq, name) in &events[31..] {
            replay.expect_event(*seq, name);
        }
    });
}

#[test]
fn capacity() {
    within(Duration::from_secs(15), || {
        let broker = Arc::new(EventBroker::new());
        let (_temp, paths, _server) = start(broker.clone());
        assert_eq!(EVENT_RING_CAPACITY, 256);
        for seq in 1..=256 {
            assert_eq!(publish(&broker, "retained"), seq);
        }
        assert_eq!(broker.retained_len(), 256);
        let mut all = Stream::open(&paths, "all", Some(0));
        for seq in 1..=256 {
            all.expect_event(seq, "retained");
        }
        assert_eq!(publish(&broker, "retained"), 257);
        assert_eq!(broker.retained_len(), 256);
        let mut replay = Stream::open(&paths, "after-one", Some(1));
        for seq in 2..=257 {
            replay.expect_event(seq, "retained");
        }
        for seq in 258..=600 {
            assert_eq!(publish(&broker, "retained"), seq);
            assert_eq!(broker.retained_len(), 256);
        }
    });
}

// Pause the slow worker after its real ack reaches the peer but before it can read
// sequence 1. Socket and pipe buffer sizes then have no effect on the lag test.
struct PausedAck {
    session: Box<dyn SessionIo>,
    resume: Option<mpsc::Receiver<()>>,
}

impl Read for PausedAck {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.session.read(buf)
    }
}
impl Write for PausedAck {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.session.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.session.flush()?;
        if let Some(resume) = self.resume.take() {
            resume
                .recv_timeout(Duration::from_secs(15))
                .map_err(io::Error::other)?;
        }
        Ok(())
    }
}
impl SessionIo for PausedAck {
    fn try_clone_reader(&self) -> io::Result<Box<dyn Read + Send>> {
        self.session.try_clone_reader()
    }
    fn shutdown_io(&self) {
        self.session.shutdown_io();
    }
}

struct ObservedHandler {
    broker: Arc<EventBroker>,
    resume_slow: Mutex<Option<mpsc::Receiver<()>>>,
    finished: mpsc::Sender<String>,
}

impl SubscribeHandler for ObservedHandler {
    fn on_subscribe(
        &self,
        mut session: Box<dyn SessionIo>,
        id: String,
        since: Option<u64>,
        stop: ShutdownWatch,
    ) {
        if id == "slow" {
            session = Box::new(PausedAck {
                session,
                resume: self.resume_slow.lock().unwrap().take(),
            });
        }
        self.broker.on_subscribe(session, id.clone(), since, stop);
        let _ = self.finished.send(id);
    }
    fn on_server_shutdown(&self) {
        self.broker.on_server_shutdown();
    }
}

#[test]
fn lagged() {
    within(Duration::from_secs(15), || {
        let broker = Arc::new(EventBroker::new());
        let (release, resume) = mpsc::channel();
        let (finished, _exits) = mpsc::channel();
        let (_temp, paths, _server) = start(Arc::new(ObservedHandler {
            broker: broker.clone(),
            resume_slow: Mutex::new(Some(resume)),
            finished,
        }));
        let mut slow = Stream::open(&paths, "slow", None);
        let mut fast = Stream::open(&paths, "fast", None);
        for seq in 1..=257 {
            assert_eq!(publish(&broker, "update"), seq);
            fast.expect_event(seq, "update");
        }
        release.send(()).expect("resume slow subscriber");
        assert_eq!(
            slow.read::<Value>(),
            json!({"kind":"Lagged", "missed":1, "next_seq":2})
        );
        slow.expect_event(2, "update");
        slow.expect_event(3, "update");
    });
}

#[test]
fn unsubscribe() {
    within(DEADLINE, || {
        let broker = Arc::new(EventBroker::new());
        let (finished, exits) = mpsc::channel();
        let (_temp, paths, server) = start(Arc::new(ObservedHandler {
            broker: broker.clone(),
            resume_slow: Mutex::new(None),
            finished,
        }));
        let idle = Stream::open(&paths, "idle", None);
        drop(idle);
        assert_eq!(
            exits
                .recv_timeout(DEADLINE)
                .expect("idle handler exited before any publish"),
            "idle"
        );
        assert_eq!(broker.subscriber_count(), 0);
        for seq in 1..=600 {
            assert_eq!(publish(&broker, "no-readers"), seq);
        }

        let mut remaining = Stream::open(&paths, "remaining", None);
        drop(Stream::open(&paths, "leaving", Some(u64::MAX)));
        assert_eq!(
            exits.recv_timeout(DEADLINE).expect("second handler exited"),
            "leaving"
        );
        assert_eq!(broker.subscriber_count(), 1);
        assert_eq!(publish(&broker, "still-live"), 601);
        remaining.expect_event(601, "still-live");
        broker.close();
        assert_eq!(
            exits
                .recv_timeout(DEADLINE)
                .expect("close joined the idle EOF watcher"),
            "remaining"
        );
        assert_eq!(broker.subscriber_count(), 0);
        drop(server);
    });
}
