//! End-to-end daemon event subscriptions (FB-13).

use std::fs;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use midway_core::{MidwayPaths, RedactedString};
use midway_daemon::{EVENT_RING_CAPACITY, EventBroker, ServeOptions, ServerHandle, serve};
use serde_json::{Value, json};
use tempfile::TempDir;

const DEADLINE: Duration = Duration::from_secs(10);
const SECRET: &str = "super-secret-event-detail";

fn fixture(label: &str) -> (TempDir, MidwayPaths) {
    #[cfg(unix)]
    let temp = TempDir::new_in("/tmp").expect("create short unix temp dir");
    #[cfg(windows)]
    let temp = TempDir::new().expect("create windows temp dir");
    let name = temp
        .path()
        .file_name()
        .and_then(|name| name.to_str())
        .expect("temp dir name");
    let paths = MidwayPaths::isolated_for_test(temp.path(), &format!("{label}-{name}"))
        .expect("isolated paths");
    #[cfg(unix)]
    {
        let len = paths.socket_path.as_os_str().len();
        assert!(
            len < 100,
            "socket path length {len} is too close to the sun_path limit: {}",
            paths.socket_path.display()
        );
    }
    write_private_file(&paths.config_path, b"");
    (temp, paths)
}

fn write_private_file(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create config parent");
        #[cfg(unix)]
        set_mode(parent, 0o700);
    }
    fs::write(path, bytes).expect("write config file");
    #[cfg(unix)]
    set_mode(path, 0o600);
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = fs::metadata(path).expect("metadata").permissions();
    permissions.set_mode(mode);
    fs::set_permissions(path, permissions).expect("set permissions");
}

fn spawn_events(paths: &MidwayPaths, args: &[&str]) -> Child {
    #[cfg(windows)]
    prepare_console();

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_midway"));
    cmd.args(args)
        .current_dir(&paths.home)
        .env("HOME", &paths.home)
        .env("USERPROFILE", &paths.home)
        .env("XDG_CONFIG_HOME", paths.home.join("xdg-config"))
        .env("XDG_DATA_HOME", paths.home.join("xdg-data"))
        .env("XDG_STATE_HOME", paths.home.join("xdg-state"))
        .env("APPDATA", paths.home.join("appdata"))
        .env("LOCALAPPDATA", paths.home.join("localappdata"))
        .env("MIDWAY_HOME", &paths.home)
        .env("MIDWAY_CONFIG_PATH", &paths.config_path)
        .env("MIDWAY_SOCKET_PATH", &paths.socket_path)
        .env("MIDWAY_DISABLE_HOST_RUNTIME", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(windows_sys::Win32::System::Threading::CREATE_NEW_PROCESS_GROUP);
    }

    cmd.spawn().expect("spawn midway daemon events")
}

fn signal_graceful(pid: u32) {
    #[cfg(unix)]
    {
        let pid = i32::try_from(pid).expect("pid fits in pid_t");
        let rc = unsafe { libc::kill(pid, libc::SIGINT) };
        assert_eq!(rc, 0, "SIGINT failed: {}", std::io::Error::last_os_error());
    }
    #[cfg(windows)]
    {
        prepare_console();
        let sent = unsafe {
            windows_sys::Win32::System::Console::GenerateConsoleCtrlEvent(
                windows_sys::Win32::System::Console::CTRL_BREAK_EVENT,
                pid,
            )
        };
        assert_ne!(
            sent,
            0,
            "GenerateConsoleCtrlEvent failed: {}",
            std::io::Error::last_os_error()
        );
    }
}

#[cfg(windows)]
fn prepare_console() {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};

    use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, TRUE};
    use windows_sys::Win32::System::Console::{
        AllocConsole, GetConsoleProcessList, SetConsoleCtrlHandler,
    };

    static INIT: Mutex<()> = Mutex::new(());
    static READY: AtomicBool = AtomicBool::new(false);
    let _guard = INIT.lock().unwrap_or_else(|err| err.into_inner());
    if READY.load(Ordering::SeqCst) {
        return;
    }
    unsafe {
        // ConPTY may already have a console attached without a visible window.
        let mut attached = [0u32; 2];
        if GetConsoleProcessList(attached.as_mut_ptr(), 2) == 0 && AllocConsole() == 0 {
            let err = std::io::Error::last_os_error();
            assert_eq!(
                err.raw_os_error(),
                i32::try_from(ERROR_ACCESS_DENIED).ok(),
                "AllocConsole failed: {err}"
            );
        }
        assert_ne!(
            SetConsoleCtrlHandler(Some(ignore_break_or_interrupt), TRUE),
            0,
            "SetConsoleCtrlHandler failed: {}",
            std::io::Error::last_os_error()
        );
    }
    READY.store(true, Ordering::SeqCst);
}

#[cfg(windows)]
unsafe extern "system" fn ignore_break_or_interrupt(ctrl: u32) -> windows_sys::core::BOOL {
    use windows_sys::Win32::Foundation::{FALSE, TRUE};
    use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, CTRL_C_EVENT};

    if ctrl == CTRL_BREAK_EVENT || ctrl == CTRL_C_EVENT {
        TRUE
    } else {
        FALSE
    }
}

fn start(paths: &MidwayPaths) -> (Arc<EventBroker>, ServerHandle) {
    let broker = Arc::new(EventBroker::new());
    let server = serve(
        paths,
        ServeOptions::new().with_subscribe_handler(broker.clone()),
    )
    .unwrap();
    server.wait_ready(DEADLINE).unwrap();
    (broker, server)
}

fn publish(broker: &EventBroker, count: usize) {
    for _ in 0..count {
        broker
            .publish("changed", RedactedString::new(SECRET))
            .unwrap();
    }
}

fn subscribers(broker: &EventBroker, expected: usize, child: &mut Child) {
    let deadline = Instant::now() + DEADLINE;
    while broker.subscriber_count() != expected {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("expected {expected} active subscriptions");
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn finish(mut child: Child, code: i32) -> String {
    let deadline = Instant::now() + DEADLINE;
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("events command timed out");
        }
        thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!stdout.contains(SECRET) && !stderr.contains(SECRET));
    assert_eq!(output.status.code(), Some(code), "{stdout} {stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    stdout
}

fn records(stdout: &str, count: usize) -> Vec<Value> {
    assert!(stdout.ends_with('\n') && !stdout.contains('\r'));
    let lines: Vec<Value> = stdout
        .split_terminator('\n')
        .map(|line| serde_json::from_str(line).expect("one JSON envelope per line"))
        .collect();
    assert_eq!(lines.len(), count);
    for line in &lines {
        assert_eq!(line["schema_version"], "1");
    }
    lines
}

fn event(seq: u64) -> Value {
    json!({"schema_version":"1","ok":true,"data":{
        "kind":"event","seq":seq,"name":"changed","detail":"[REDACTED]"
    }})
}

#[test]
fn limit() {
    let (_temp, paths) = fixture("limit");
    let (broker, _server) = start(&paths);
    let mut child = spawn_events(&paths, &["daemon", "events", "--json", "--limit", "3"]);
    subscribers(&broker, 1, &mut child);
    publish(&broker, 4);
    assert_eq!(
        records(&finish(child, 0), 3),
        [event(1), event(2), event(3)]
    );
}

#[test]
fn exit() {
    let (_temp, paths) = fixture("exit");
    let (broker, server) = start(&paths);
    let mut child = spawn_events(&paths, &["daemon", "events", "--limit", "2"]);
    subscribers(&broker, 1, &mut child);
    publish(&broker, 2);
    assert_eq!(
        finish(child, 0),
        "1 changed [REDACTED]\n2 changed [REDACTED]\n"
    );

    server.shutdown().unwrap();

    let (_temp, paths) = fixture("eof");
    let (broker, server) = start(&paths);
    publish(&broker, 1);
    let mut child = spawn_events(&paths, &["daemon", "events", "--json"]);
    subscribers(&broker, 1, &mut child);
    // Observe a flushed live record before shutdown. The retained event is skipped.
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    thread::spawn(move || {
        use std::io::{BufRead, BufReader, Read};
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        tx.send(line).unwrap();
        let mut tail = String::new();
        reader.read_to_string(&mut tail).unwrap();
        tx.send(tail).unwrap();
    });
    publish(&broker, 1);
    let first = rx.recv_timeout(DEADLINE).unwrap();
    assert_eq!(records(&first, 1), [event(2)]);
    broker.close();
    server.shutdown().unwrap();
    assert_eq!(finish(child, 0), "");
    assert_eq!(rx.recv_timeout(DEADLINE).unwrap(), "");
}

#[test]
fn since() {
    let (_temp, paths) = fixture("since");
    let (broker, _server) = start(&paths);
    let replay = |cursor| {
        let child = spawn_events(
            &paths,
            &[
                "daemon", "events", "--since", cursor, "--limit", "2", "--json",
            ],
        );
        records(&finish(child, 0), 2)
    };
    publish(&broker, 4);
    assert_eq!(replay("2"), [event(3), event(4)]);
    publish(&broker, EVENT_RING_CAPACITY + 5 - 4);
    // Sequences 1..=5 were evicted. Cursor 1 already consumed the first one.
    for (cursor, missed) in [("1", 4), ("0", 5)] {
        let lagged = json!({"schema_version":"1","ok":true,"data":{
            "kind":"lagged","missed":missed,"next_seq":6
        }});
        assert_eq!(replay(cursor), [lagged, event(6)]);
    }
    let child = spawn_events(
        &paths,
        &["daemon", "events", "--since", "0", "--limit", "1"],
    );
    assert_eq!(finish(child, 0), "lagged missed=5 next_seq=6\n");
}

#[test]
fn human() {
    let (_temp, paths) = fixture("human");
    let (broker, _server) = start(&paths);
    publish(&broker, 1);
    let child = spawn_events(
        &paths,
        &["daemon", "events", "--since", "0", "--limit", "1"],
    );
    assert_eq!(finish(child, 0), "1 changed [REDACTED]\n");
    let child = spawn_events(
        &paths,
        &["--json", "daemon", "events", "--since", "0", "--limit", "1"],
    );
    assert_eq!(records(&finish(child, 0), 1), [event(1)]);
}

#[test]
fn cancel() {
    let (_temp, paths) = fixture("cancel");
    let (broker, _server) = start(&paths);
    let mut child = spawn_events(&paths, &["daemon", "events"]);
    subscribers(&broker, 1, &mut child);
    signal_graceful(child.id());
    subscribers(&broker, 0, &mut child);
    assert_eq!(finish(child, 0), "");

    let mut child = spawn_events(&paths, &["daemon", "events"]);
    subscribers(&broker, 1, &mut child);
    drop(child.stdout.take());
    publish(&broker, 1);
    subscribers(&broker, 0, &mut child);
    assert_eq!(finish(child, 0), "");
}

#[test]
fn offline() {
    let (_temp, paths) = fixture("offline");
    let child = spawn_events(&paths, &["daemon", "events", "--json"]);
    let lines = records(&finish(child, 20), 1);
    assert_eq!(lines[0]["ok"], false);
    assert!(lines[0].get("data").is_none());
    let error = &lines[0]["error"];
    assert_eq!(error["code"], "MW-IPC-002");
    assert_eq!(error["category"], "Ipc");
    assert_eq!(error["retryable"], true);
    assert_eq!(
        error["hint"],
        "Start the daemon with midway daemon serve, then retry."
    );

    let child = spawn_events(&paths, &["daemon", "events", "--limit", "0", "--json"]);
    assert_eq!(
        records(&finish(child, 2), 1)[0]["error"]["code"],
        "MW-CLI-001"
    );
}
