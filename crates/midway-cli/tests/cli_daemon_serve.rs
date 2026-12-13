//! `midway daemon serve` foreground lifecycle checks (FB-14).

use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use midway_core::MidwayPaths;
use midway_daemon::{DaemonClient, DaemonReply, DaemonRequest, InstanceRecord};
use tempfile::TempDir;

const PHASE: Duration = Duration::from_secs(10);

struct ReadyInfo {
    pid: u32,
    endpoint: String,
}

struct Finished {
    status: ExitStatus,
    stdout: String,
    stderr: String,
}

struct ServeChild {
    child: Child,
    line_rx: Receiver<std::io::Result<String>>,
    stdout_done: Receiver<std::io::Result<()>>,
    stderr_rx: Receiver<Vec<u8>>,
    reaped: bool,
}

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

fn spawn_serve(paths: &MidwayPaths, args: &[&str]) -> ServeChild {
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

    let mut child = cmd.spawn().expect("spawn midway daemon serve");
    let stdout = child.stdout.take().expect("capture stdout");
    let stderr = child.stderr.take().expect("capture stderr");
    let (line_tx, line_rx) = mpsc::channel();
    let (done_tx, stdout_done) = mpsc::channel();
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => {
                    let _ = done_tx.send(Ok(()));
                    break;
                }
                Ok(_) => {
                    if line_tx.send(Ok(line.clone())).is_err() {
                        let _ = done_tx.send(Ok(()));
                        break;
                    }
                }
                Err(err) => {
                    let _ = line_tx.send(Err(err));
                    let _ = done_tx.send(Ok(()));
                    break;
                }
            }
        }
    });
    let (stderr_tx, stderr_rx) = mpsc::channel();
    thread::spawn(move || {
        let mut buffer = Vec::new();
        let mut reader = stderr;
        let _ = reader.read_to_end(&mut buffer);
        let _ = stderr_tx.send(buffer);
    });
    ServeChild {
        child,
        line_rx,
        stdout_done,
        stderr_rx,
        reaped: false,
    }
}

impl ServeChild {
    fn read_ready(&mut self) -> String {
        match self.line_rx.recv_timeout(PHASE) {
            Ok(Ok(line)) => line,
            Ok(Err(err)) => panic!("failed to read ready line: {err}"),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("timed out waiting for the ready line");
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let status = self.child.try_wait().expect("inspect early exit");
                panic!("daemon closed stdout before ready, status={status:?}");
            }
        }
    }

    fn signal_graceful(&self) {
        signal_graceful(self.child.id());
    }

    fn finish(mut self, timeout: Duration) -> Finished {
        let status = wait_deadline(&mut self.child, timeout);
        self.reaped = true;
        let _ = self.stdout_done.recv_timeout(PHASE);
        let stderr = match self.stderr_rx.recv_timeout(PHASE) {
            Ok(bytes) => String::from_utf8(bytes).expect("stderr utf-8"),
            Err(err) => panic!("stderr was not drained: {err}"),
        };
        let mut stdout = String::new();
        while let Ok(item) = self.line_rx.try_recv() {
            stdout.push_str(&item.expect("stdout line"));
        }
        Finished {
            status,
            stdout,
            stderr,
        }
    }
}

impl Drop for ServeChild {
    fn drop(&mut self) {
        if self.reaped {
            return;
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn wait_deadline(child: &mut Child, timeout: Duration) -> ExitStatus {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        thread::sleep(timeout);
        let _ = tx.send(());
    });
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status,
            Ok(None) => {}
            Err(err) => panic!("failed to wait for daemon: {err}"),
        }
        if rx.try_recv().is_ok() {
            let _ = child.kill();
            return child.wait().expect("reap daemon after timeout");
        }
        thread::park_timeout(Duration::from_millis(20));
    }
}

fn signal_graceful(pid: u32) {
    #[cfg(unix)]
    {
        let pid = i32::try_from(pid).expect("pid fits in pid_t");
        let rc = unsafe { libc::kill(pid, libc::SIGTERM) };
        assert_eq!(rc, 0, "SIGTERM failed: {}", std::io::Error::last_os_error());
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
        // Under ConPTY / headless Windows CI (`windows-latest`), a console is already
        // attached even when `GetConsoleWindow()` returns NULL, so `AllocConsole()`
        // fails with `ERROR_ACCESS_DENIED`. Check attachment via `GetConsoleProcessList`
        // and only allocate when no console is attached.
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

fn parse_ready(line: &str, json: bool) -> ReadyInfo {
    assert!(
        line.ends_with('\n') && line.matches('\n').count() == 1,
        "ready output must be one flushed line: {line:?}"
    );
    let trimmed = line.trim_end_matches(['\n', '\r']);
    if json {
        let value: serde_json::Value = serde_json::from_str(trimmed).expect("ready json");
        assert_eq!(value["schema_version"].as_str(), Some("1"));
        assert!(value["schema_version"].as_u64().is_none());
        assert_eq!(value["ok"].as_bool(), Some(true));
        assert!(value.get("error").is_none());
        let data = &value["data"];
        assert_eq!(data["protocol_version"].as_u64(), Some(1));
        assert!(data["protocol_version"].is_number());
        let pid = u32::try_from(data["pid"].as_u64().expect("pid number")).expect("pid u32");
        assert!(data["pid"].is_number());
        let endpoint = data["endpoint"]
            .as_str()
            .expect("endpoint string")
            .to_owned();
        assert_eq!(data["ready"].as_bool(), Some(true));
        let endpoint_json = serde_json::to_string(&endpoint).expect("escape endpoint");
        let expected = format!(
            r#"{{"schema_version":"1","ok":true,"data":{{"protocol_version":1,"pid":{pid},"endpoint":{endpoint_json},"ready":true}}}}"#
        );
        assert_eq!(trimmed, expected, "ready JSON must be one compact envelope");
        return ReadyInfo { pid, endpoint };
    }
    let rest = trimmed
        .strip_prefix("ready pid=")
        .expect("human ready prefix");
    let (pid, endpoint) = rest.split_once(" endpoint=").expect("human endpoint");
    let pid = pid.parse::<u32>().expect("human pid");
    ReadyInfo {
        pid,
        endpoint: endpoint.to_owned(),
    }
}

fn connect_endpoint(paths: &MidwayPaths, endpoint: &str) -> DaemonClient {
    let mut probe = paths.clone();
    probe.socket_path = PathBuf::from(endpoint);
    DaemonClient::connect(&probe).expect("connect to announced endpoint")
}

fn assert_serving(paths: &MidwayPaths, child: &mut Child, info: &ReadyInfo) {
    assert_eq!(info.pid, child.id(), "ready pid must be the child pid");
    assert!(
        child.try_wait().expect("probe liveness").is_none(),
        "daemon exited before the client connected"
    );
    assert!(
        InstanceRecord::path(paths).is_file(),
        "pid record must exist while the daemon is alive"
    );
    #[cfg(unix)]
    assert!(
        Path::new(&info.endpoint).exists(),
        "unix socket must exist while the daemon is alive"
    );
    let mut client = connect_endpoint(paths, &info.endpoint);
    let reply = client
        .query_status("ready-probe", 1)
        .expect("status while the same pid is alive");
    match reply {
        DaemonReply::Status {
            protocol_version,
            pid,
            endpoint,
            ready,
        } => {
            assert_eq!(protocol_version, 1);
            assert_eq!(pid, info.pid);
            assert_eq!(endpoint, info.endpoint);
            assert!(ready);
        }
        other => panic!("expected status reply, got {other:?}"),
    }
}

fn assert_config_failure(paths: &MidwayPaths, config: &Path, code: &str) {
    let config = config.to_str().expect("config path utf-8");
    let child = spawn_serve(paths, &["daemon", "serve", "--config", config]);
    let finished = child.finish(PHASE);
    assert_eq!(
        finished.status.code(),
        Some(10),
        "config failure must exit 10, stderr={}",
        finished.stderr
    );
    assert!(
        finished.stderr.starts_with(&format!("error[{code}]:")),
        "stderr={:?}",
        finished.stderr
    );
    assert!(
        finished.stdout.is_empty(),
        "config failure must not print a ready line: {:?}",
        finished.stdout
    );
    assert!(
        !InstanceRecord::path(paths).exists(),
        "config failure must not publish a pid record"
    );
    #[cfg(unix)]
    assert!(
        !paths.socket_path.exists(),
        "config failure must not create the socket"
    );
    assert!(
        DaemonClient::connect(paths).is_err(),
        "config failure must not leave a connectable endpoint"
    );
}

fn stop_clean(child: ServeChild) {
    child.signal_graceful();
    let finished = child.finish(PHASE);
    assert_eq!(
        finished.status.code(),
        Some(0),
        "graceful shutdown must exit 0, stdout={:?} stderr={:?}",
        finished.stdout,
        finished.stderr
    );
    assert!(
        finished.stderr.is_empty(),
        "unexpected stderr: {:?}",
        finished.stderr
    );
}

#[test]
fn ready() {
    let (_temp, paths) = fixture("ready");
    let help = Command::new(env!("CARGO_BIN_EXE_midway"))
        .args(["daemon", "serve", "--help"])
        .env("MIDWAY_DISABLE_HOST_RUNTIME", "1")
        .output()
        .expect("daemon serve help");
    assert_eq!(help.status.code(), Some(0));
    let help_text = String::from_utf8(help.stdout).expect("help utf-8");
    assert!(help_text.contains("--foreground"));
    assert!(help_text.contains("--config"));
    assert!(help.stderr.is_empty());

    let mut child = spawn_serve(&paths, &["daemon", "serve"]);
    let info = parse_ready(&child.read_ready(), false);
    assert_serving(&paths, &mut child.child, &info);

    let conflict = spawn_serve(&paths, &["daemon", "serve"]);
    let conflicted = conflict.finish(PHASE);
    assert_eq!(
        conflicted.status.code(),
        Some(20),
        "live instance must exit 20, stderr={}",
        conflicted.stderr
    );
    assert!(
        conflicted.stderr.starts_with("error[MW-IPC-005]:"),
        "stderr={:?}",
        conflicted.stderr
    );
    assert!(
        conflicted.stdout.is_empty(),
        "conflict must not announce ready: {:?}",
        conflicted.stdout
    );
    assert_serving(&paths, &mut child.child, &info);
    stop_clean(child);

    let mut foreground = spawn_serve(&paths, &["--json", "daemon", "serve", "--foreground"]);
    let info = parse_ready(&foreground.read_ready(), true);
    assert_serving(&paths, &mut foreground.child, &info);
    stop_clean(foreground);
}

#[test]
fn hello() {
    let (_temp, paths) = fixture("hello");
    let mut child = spawn_serve(&paths, &["daemon", "serve", "--foreground"]);
    let info = parse_ready(&child.read_ready(), false);
    assert_serving(&paths, &mut child.child, &info);
    let mut client = connect_endpoint(&paths, &info.endpoint);
    let (id, reply) = client
        .send_raw_request("req-hello", &DaemonRequest::Hello { version: 1 })
        .expect("hello roundtrip");
    assert_eq!(id, "req-hello");
    assert_eq!(
        reply,
        DaemonReply::Hello {
            protocol_version: 1,
        }
    );
    stop_clean(child);
}

#[test]
fn term() {
    let (_temp, paths) = fixture("term");
    let mut child = spawn_serve(&paths, &["daemon", "serve"]);
    let info = parse_ready(&child.read_ready(), false);
    assert_eq!(info.pid, child.child.id());
    assert!(child.child.try_wait().expect("idle probe").is_none());
    child.signal_graceful();
    let finished = child.finish(PHASE);
    assert_eq!(
        finished.status.code(),
        Some(0),
        "platform graceful signal must exit 0, stdout={:?} stderr={:?}",
        finished.stdout,
        finished.stderr
    );
    assert!(finished.stderr.is_empty(), "stderr={:?}", finished.stderr);
    assert!(
        finished.stdout.is_empty(),
        "no second ready line after shutdown: {:?}",
        finished.stdout
    );
}

#[test]
fn config() {
    let (_temp, paths) = fixture("config");
    let malformed = paths.home.join("malformed.toml");
    write_private_file(&malformed, b"private-marker = true\n");
    assert_config_failure(&paths, &malformed, "MW-CFG-001");

    #[cfg(unix)]
    {
        let loose = paths.home.join("loose.toml");
        write_private_file(&loose, b"");
        set_mode(&loose, 0o644);
        assert_config_failure(&paths, &loose, "MW-CFG-002");
    }
    #[cfg(windows)]
    {
        let not_file = paths.home.join("not-a-file.toml");
        fs::create_dir(&not_file).expect("unsafe non-file config");
        assert_config_failure(&paths, &not_file, "MW-CFG-002");
    }

    let outside = paths.home.join("..").join("mw-fb14-outside.toml");
    assert!(
        outside.is_absolute(),
        "outside config path must be absolute"
    );
    assert_config_failure(&paths, &outside, "MW-CFG-002");
    assert!(
        paths.config_path.is_file(),
        "the valid default config must remain in place"
    );
}

#[test]
fn cleanup() {
    let (_temp, paths) = fixture("cleanup");
    let mut child = spawn_serve(&paths, &["daemon", "serve"]);
    let info = parse_ready(&child.read_ready(), false);
    assert_serving(&paths, &mut child.child, &info);
    let endpoint = info.endpoint.clone();
    stop_clean(child);

    assert!(
        !InstanceRecord::path(&paths).exists(),
        "graceful exit must remove the pid record"
    );
    #[cfg(unix)]
    assert!(
        !Path::new(&endpoint).exists(),
        "graceful exit must remove the owned unix socket"
    );
    assert!(
        DaemonClient::connect(&paths).is_err(),
        "the previous endpoint must not accept connections after shutdown"
    );

    let mut restarted = spawn_serve(&paths, &["daemon", "serve"]);
    let again = parse_ready(&restarted.read_ready(), false);
    assert_serving(&paths, &mut restarted.child, &again);
    assert_eq!(again.endpoint, endpoint);
    stop_clean(restarted);
    assert!(!InstanceRecord::path(&paths).exists());
}
