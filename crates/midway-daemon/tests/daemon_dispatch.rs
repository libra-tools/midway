use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use midway_core::{ErrorCode, SCHEMA_VERSION};
use midway_daemon::{
    DaemonClient, DaemonReply, DaemonRequest, MAX_PROTOCOL_VERSION, MIN_PROTOCOL_VERSION,
    RequestLog, ServeOptions, WORKER_SLOTS, serve,
};
use midway_ipc::{IpcEnvelope, decode_frame, encode_frame};
use serde::Deserialize;
use serde_json::Value;
use tempfile::TempDir;

const DEADLINE: Duration = Duration::from_secs(5);

fn start(
    label: &str,
    options: ServeOptions,
) -> (
    TempDir,
    midway_core::MidwayPaths,
    midway_daemon::ServerHandle,
) {
    let temp = TempDir::new().expect("create isolated daemon home");
    let paths = midway_core::MidwayPaths::isolated_for_test(&temp.path().join("home"), label)
        .expect("build isolated paths");
    let server = serve(&paths, options).expect("serve isolated daemon");
    server.wait_ready(DEADLINE).expect("daemon became ready");
    (temp, paths, server)
}

fn request_frame(request_id: &str, request: &DaemonRequest) -> Vec<u8> {
    let envelope = IpcEnvelope {
        schema_version: SCHEMA_VERSION.to_owned(),
        request_id: request_id.to_owned(),
        payload: request.clone(),
    };
    encode_frame(&envelope).expect("encode request frame")
}

#[test]
fn hello() {
    let (temp, paths, server) = start("fb12-hello", ServeOptions::new());
    let mut client = DaemonClient::connect(&paths).expect("connect hello client");
    let (id, reply) = client
        .send_raw_request(
            "req-hello",
            &DaemonRequest::Hello {
                version: MIN_PROTOCOL_VERSION,
            },
        )
        .expect("hello roundtrip");
    assert_eq!(id, "req-hello");
    assert_eq!(
        reply,
        DaemonReply::Hello {
            protocol_version: MAX_PROTOCOL_VERSION,
        }
    );
    server.shutdown().expect("shutdown hello daemon");
    drop(temp);
}

#[test]
fn status() {
    let log = Arc::new(RequestLog::new());
    let (temp, paths, server) = start(
        "fb12-status",
        ServeOptions::new().with_request_log(Arc::clone(&log)),
    );
    let mut client = DaemonClient::connect(&paths).expect("connect status client");
    let reply = client
        .query_status("req-status", MIN_PROTOCOL_VERSION)
        .expect("status roundtrip");
    let seen = log.snapshot();
    assert_eq!(seen.len(), 1, "status client sends one business request");
    assert_eq!(
        seen[0],
        DaemonRequest::Status {
            version: MIN_PROTOCOL_VERSION,
        }
    );
    match reply {
        DaemonReply::Status {
            protocol_version,
            pid,
            endpoint,
            ready,
        } => {
            assert_eq!(protocol_version, MAX_PROTOCOL_VERSION);
            assert_eq!(pid, server.pid());
            assert_eq!(endpoint, server.endpoint());
            assert!(ready);
            assert!(server.is_ready());
        }
        other => panic!("expected status reply, got {other:?}"),
    }
    server.shutdown().expect("shutdown status daemon");
    drop(temp);
}

#[test]
fn negotiated() {
    let (temp, paths, server) = start("fb12-negotiated", ServeOptions::new());
    let mut client = DaemonClient::connect(&paths).expect("connect negotiated client");
    let frame = request_frame(
        "req-negotiated",
        &DaemonRequest::Hello {
            version: MIN_PROTOCOL_VERSION,
        },
    );
    client.write_bytes(&frame).expect("write negotiated hello");
    let envelope: IpcEnvelope<Value> = decode_frame(&mut client).expect("decode negotiated reply");
    assert_eq!(envelope.schema_version, SCHEMA_VERSION);
    assert_eq!(envelope.request_id, "req-negotiated");
    assert_eq!(envelope.payload["kind"], "Hello");
    assert_eq!(envelope.payload["protocol_version"], 1);
    assert!(envelope.payload["protocol_version"].is_number());
    server.shutdown().expect("shutdown negotiated daemon");
    drop(temp);
}

#[test]
fn unsupported() {
    let (temp, paths, server) = start("fb12-unsupported", ServeOptions::new());
    let cases = [
        ("req-hello-0", DaemonRequest::Hello { version: 0 }),
        ("req-hello-2", DaemonRequest::Hello { version: 2 }),
        ("req-status-0", DaemonRequest::Status { version: 0 }),
        ("req-status-2", DaemonRequest::Status { version: 2 }),
    ];
    for (request_id, request) in cases {
        let mut client = DaemonClient::connect(&paths).expect("connect unsupported client");
        let (id, reply) = client
            .send_raw_request(request_id, &request)
            .expect("unsupported roundtrip");
        assert_eq!(id, request_id);
        match reply {
            DaemonReply::Unsupported { code, min, max } => {
                assert_eq!(code, ErrorCode::UnsupportedProtocol.entry().code);
                assert_eq!(min, 1);
                assert_eq!(max, 1);
            }
            DaemonReply::Hello { .. } | DaemonReply::Status { .. } => {
                panic!("version outside [1, 1] returned a success payload: {reply:?}");
            }
        }
    }
    server.shutdown().expect("shutdown unsupported daemon");
    drop(temp);
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
enum RangePayload {
    Unsupported { code: String, min: u32, max: u32 },
}

#[test]
fn range() {
    let (temp, paths, server) = start("fb12-range", ServeOptions::new());
    let mut client = DaemonClient::connect(&paths).expect("connect range client");
    let frame = request_frame("req-range", &DaemonRequest::Hello { version: 0 });
    client
        .write_bytes(&frame)
        .expect("write out-of-range hello");
    let envelope: IpcEnvelope<RangePayload> =
        decode_frame(&mut client).expect("decode structured range");
    assert_eq!(envelope.request_id, "req-range");
    let RangePayload::Unsupported { code, min, max } = envelope.payload;
    assert_eq!(code, "MW-IPC-001");
    assert_eq!(min, MIN_PROTOCOL_VERSION);
    assert_eq!(max, MAX_PROTOCOL_VERSION);
    assert_eq!(min, 1);
    assert_eq!(max, 1);
    server.shutdown().expect("shutdown range daemon");
    drop(temp);
}

fn within_deadline<T: Send + 'static>(label: &str, run: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        let _ = tx.send(run());
    });
    let result = rx
        .recv_timeout(DEADLINE)
        .unwrap_or_else(|error| panic!("{label}: {error}"));
    worker.join().expect("join timed operation");
    result
}

fn check_status(
    paths: &midway_core::MidwayPaths,
    request_id: &'static str,
    server: &midway_daemon::ServerHandle,
) {
    let paths = paths.clone();
    let reply = within_deadline(request_id, move || {
        DaemonClient::connect(&paths)?.query_status(request_id, MIN_PROTOCOL_VERSION)
    })
    .expect("status roundtrip while peers are paused");
    assert_eq!(
        reply,
        DaemonReply::Status {
            protocol_version: MAX_PROTOCOL_VERSION,
            pid: server.pid(),
            endpoint: server.endpoint().to_owned(),
            ready: true,
        }
    );
}

#[test]
fn concurrent() {
    let (temp, paths, server) = start("fb12-concurrent", ServeOptions::new());
    let mut paused = DaemonClient::connect(&paths).expect("connect paused client");
    let frame = request_frame(
        "req-a",
        &DaemonRequest::Hello {
            version: MIN_PROTOCOL_VERSION,
        },
    );
    assert!(
        frame.len() > 2,
        "hello frame must be longer than the paused prefix"
    );
    paused
        .write_bytes(&frame[..2])
        .expect("pause client A after a partial header");

    let paths_b = paths.clone();
    let (tx, rx) = mpsc::channel();
    let status_thread = thread::spawn(move || {
        let result = (|| {
            let mut client = DaemonClient::connect(&paths_b)?;
            client.query_status("req-b", MIN_PROTOCOL_VERSION)
        })();
        let _ = tx.send(result);
    });
    let status = match rx.recv_timeout(DEADLINE) {
        Ok(result) => result.expect("client B status"),
        Err(error) => {
            let _ = server.shutdown();
            let _ = status_thread.join();
            panic!("client B did not finish while client A was paused: {error}");
        }
    };
    match status {
        DaemonReply::Status {
            protocol_version,
            pid,
            endpoint,
            ready,
        } => {
            assert_eq!(protocol_version, 1);
            assert_eq!(pid, server.pid());
            assert_eq!(endpoint, server.endpoint());
            assert!(ready);
        }
        other => panic!("client B expected Status, got {other:?}"),
    }

    paused
        .write_bytes(&frame[2..])
        .expect("finish client A hello");
    let (reply_tx, reply_rx) = mpsc::channel();
    let reply_thread = thread::spawn(move || {
        let result = paused.read_reply();
        let _ = reply_tx.send(result);
    });
    let (id, reply) = match reply_rx.recv_timeout(DEADLINE) {
        Ok(result) => result.expect("client A hello reply"),
        Err(error) => {
            let _ = server.shutdown();
            let _ = reply_thread.join();
            panic!("client A hello did not finish: {error}");
        }
    };
    assert_eq!(id, "req-a");
    assert_eq!(
        reply,
        DaemonReply::Hello {
            protocol_version: 1,
        }
    );
    status_thread.join().expect("join client B");
    reply_thread.join().expect("join client A reader");
    server.shutdown().expect("shutdown concurrent daemon");
    drop(temp);

    let (_temp, paths, server) = start("fb12-saturation", ServeOptions::new());
    let mut paused = Vec::with_capacity(WORKER_SLOTS);
    for _ in 0..WORKER_SLOTS - 1 {
        let mut client = DaemonClient::connect(&paths).expect("connect partial-frame client");
        client
            .write_bytes(&frame[..2])
            .expect("write only the header prefix");
        paused.push(client);
    }
    check_status(&paths, "req-16", &server);

    let mut fifteenth = paused.pop().expect("take the fifteenth paused client");
    let paths_last = paths.clone();
    let prefix = frame[..2].to_vec();
    paused.push(within_deadline("fill the last slot", move || {
        let mut client = DaemonClient::connect(&paths_last).expect("connect final paused client");
        // A reply proves this connection has a worker even on a buffered Unix listener.
        client
            .query_hello("req-last-slot", MIN_PROTOCOL_VERSION)
            .expect("admit final worker");
        client.write_bytes(&prefix).expect("pause final worker");
        client
    }));
    let (id, hello) = within_deadline("release the fifteenth slot", move || {
        fifteenth
            .write_bytes(&frame[2..])
            .expect("complete the partial frame");
        let reply = fifteenth.read_reply().expect("read fifteenth reply");
        drop(fifteenth);
        reply
    });
    assert_eq!(id, "req-a");
    assert_eq!(
        hello,
        DaemonReply::Hello {
            protocol_version: MAX_PROTOCOL_VERSION
        }
    );
    check_status(&paths, "req-17", &server);

    assert_eq!(paused.len(), WORKER_SLOTS - 1);
    within_deadline("shutdown with silent clients", move || server.shutdown())
        .expect("join all paused workers");
    drop(paused);
}
