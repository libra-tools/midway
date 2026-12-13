//! Time daemon startup through the first flushed ready line and verify CI artifacts (FB-25).

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use midway_core::MidwayPaths;
use serde::{Deserialize, Serialize};
use tempfile::TempDir;

const STARTUP_DEADLINE: Duration = Duration::from_secs(20);
const SHUTDOWN_DEADLINE: Duration = Duration::from_secs(10);

const VERSION: &str = env!("CARGO_PKG_VERSION");
const PLATFORMS: [&str; 3] = ["linux", "macos", "windows"];

#[cfg(target_os = "linux")]
#[test]
fn linux_ready() {
    measure_ready("linux");
}

#[cfg(target_os = "macos")]
#[test]
fn macos_ready() {
    measure_ready("macos");
}

#[cfg(target_os = "windows")]
#[test]
fn windows_ready() {
    measure_ready("windows");
}

fn resolve_binary() -> PathBuf {
    let Some(raw) = std::env::var_os("MIDWAY_RELEASE_BIN") else {
        return PathBuf::from(env!("CARGO_BIN_EXE_midway"));
    };
    let path = PathBuf::from(raw);
    assert!(
        path.is_file(),
        "missing MIDWAY_RELEASE_BIN: {}",
        path.display()
    );
    let bin = path.canonicalize().expect("resolve release binary");
    let output = Command::new(&bin)
        .arg("version")
        .output()
        .expect("run midway version");
    assert!(output.status.success(), "version failed: {output:?}");
    assert!(
        output.stderr.is_empty(),
        "unexpected version stderr: {output:?}"
    );
    let stdout = String::from_utf8(output.stdout).expect("version stdout");
    assert_eq!(stdout.trim(), format!("midway {VERSION}"));
    bin
}

struct Fixture {
    _temp: TempDir,
    paths: MidwayPaths,
}

fn make_fixture(label: &str) -> Fixture {
    #[cfg(unix)]
    let temp = TempDir::new_in("/tmp").expect("create short unix temp dir");
    #[cfg(windows)]
    let temp = TempDir::new().expect("create windows temp dir");
    #[cfg(unix)]
    set_mode(temp.path(), 0o700);
    let name = temp
        .path()
        .file_name()
        .and_then(|item| item.to_str())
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
    Fixture { _temp: temp, paths }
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

struct ServeChild {
    child: Child,
    reaped: bool,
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
        // Under ConPTY / headless Windows CI, a console may already be attached even when
        // no window is visible. Only allocate a console when GetConsoleProcessList says
        // the process has none. Matches crates/midway-cli/tests/cli_events.rs.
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

fn parse_ready_pid(line: &str) -> u32 {
    assert!(
        line.ends_with('\n') && line.matches('\n').count() == 1,
        "ready output must be one flushed line: {line:?}"
    );
    let trimmed = line.trim_end_matches(['\n', '\r']);
    let value: serde_json::Value = serde_json::from_str(trimmed).expect("ready json");
    assert_eq!(value["ok"].as_bool(), Some(true), "ready envelope ok");
    let data = &value["data"];
    assert_eq!(data["ready"].as_bool(), Some(true), "ready flag");
    u32::try_from(data["pid"].as_u64().expect("pid number")).expect("pid u32")
}

fn measure_ready(platform: &str) {
    let bin = resolve_binary();
    let fixture = make_fixture(platform);
    let paths = &fixture.paths;
    #[cfg(windows)]
    prepare_console();

    let mut cmd = Command::new(bin);
    cmd.args(["daemon", "serve", "--json"])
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

    let (tx, rx) = mpsc::channel();
    let started = Instant::now();
    let child = cmd.spawn().expect("spawn midway daemon serve");
    let mut daemon = ServeChild {
        child,
        reaped: false,
    };
    let stdout = daemon.child.stdout.take().expect("capture stdout");
    thread::spawn(move || {
        let mut line = String::new();
        let result = BufReader::new(stdout).read_line(&mut line);
        let elapsed = started.elapsed();
        let _ = tx.send((result, line, elapsed));
    });
    let mut stderr = daemon.child.stderr.take().expect("capture stderr");
    let drain = thread::spawn(move || {
        let mut bytes = Vec::new();
        stderr.read_to_end(&mut bytes).expect("read stderr");
        bytes
    });
    let (result, line, elapsed) = rx
        .recv_timeout(STARTUP_DEADLINE.saturating_sub(started.elapsed()))
        .expect("expected ready line within 20s");
    result.expect("read ready line");
    let pid = parse_ready_pid(&line);
    assert_eq!(pid, daemon.child.id(), "ready pid");
    assert!(daemon.child.try_wait().expect("probe liveness").is_none());
    signal_graceful(pid);
    let shutdown = Instant::now();
    let status = loop {
        if let Some(status) = daemon.child.try_wait().expect("wait for shutdown") {
            daemon.reaped = true;
            break status;
        }
        assert!(shutdown.elapsed() < SHUTDOWN_DEADLINE, "shutdown timed out");
        thread::sleep(Duration::from_millis(20));
    };
    let stderr = drain.join().expect("join stderr reader");
    assert_eq!(
        status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&stderr)
    );
    assert!(
        stderr.is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&stderr)
    );

    let ready_us = u64::try_from(elapsed.as_micros()).expect("ready time fits u64");
    let ready_ms = elapsed.as_secs_f64() * 1000.0;
    assert!(ready_us > 0);
    assert!(ready_ms.is_finite() && ready_ms > 0.0);
    assert!(elapsed <= STARTUP_DEADLINE);
    let version = VERSION;
    eprintln!(
        "startup_latency result platform={platform} ready_ms={ready_ms:.3} ready_us={ready_us} version={version}"
    );
    if let Some(out) = std::env::var_os("MIDWAY_STARTUP_LATENCY_OUT") {
        let path = PathBuf::from(out);
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent).expect("create artifact directory");
        }
        let record = StartupRecord {
            platform: platform.into(),
            ready_ms,
            ready_us,
            version: version.into(),
        };
        fs::write(
            path,
            serde_json::to_vec(&record).expect("encode startup record"),
        )
        .expect("write startup artifact");
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct StartupRecord {
    platform: String,
    ready_ms: f64,
    ready_us: u64,
    version: String,
}

fn summarize_dir(dir: &Path, expected_version: &str) -> Result<[StartupRecord; 3], String> {
    let mut records = BTreeMap::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let record: StartupRecord =
            serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        let platform = &record.platform;
        if !PLATFORMS.contains(&platform.as_str()) {
            return Err(format!("unknown platform: {platform}"));
        }
        if record.version != expected_version {
            return Err(format!(
                "{platform}: expected version {expected_version}, got {}",
                record.version
            ));
        }
        if !record.ready_ms.is_finite() || record.ready_ms <= 0.0 || record.ready_us == 0 {
            return Err(format!("invalid latency: {record:?}"));
        }
        if records.contains_key(platform) {
            return Err(format!("duplicate platform: {platform}"));
        }
        records.insert(platform.clone(), record);
    }
    let missing: Vec<_> = PLATFORMS
        .into_iter()
        .filter(|p| !records.contains_key(*p))
        .collect();
    if !missing.is_empty() {
        return Err(format!("missing platforms: {}", missing.join(", ")));
    }
    Ok(PLATFORMS.map(|p| records.remove(p).expect("checked completeness")))
}

#[test]
fn summary() {
    let temp = TempDir::new().expect("summary fixture");
    let dir = temp.path();
    let check = || summarize_dir(dir, VERSION);
    let empty = check().unwrap_err();
    for name in PLATFORMS {
        assert!(empty.contains(name));
    }
    let fixture = |platform: &str| {
        serde_json::json!({
            "platform": platform, "version": VERSION, "ready_ms": 1.25, "ready_us": 1250
        })
    };
    for name in PLATFORMS {
        fs::write(dir.join(format!("{name}.json")), fixture(name).to_string())
            .expect("write fixture");
    }
    assert_eq!(
        check().expect("complete set").map(|r| r.platform),
        PLATFORMS
    );
    for name in PLATFORMS {
        let path = dir.join(format!("{name}.json"));
        fs::remove_file(&path).expect("omit platform");
        assert!(check().unwrap_err().contains(name));
        fs::write(path, fixture(name).to_string()).expect("restore platform");
    }

    let extra = dir.join("extra.json");
    fs::write(&extra, fixture("linux").to_string()).expect("duplicate fixture");
    assert!(check().unwrap_err().contains("duplicate"));
    fs::write(&extra, fixture("other").to_string()).expect("unknown fixture");
    assert!(check().unwrap_err().contains("unknown"));
    fs::remove_file(extra).expect("remove extra record");
    let path = dir.join("linux.json");
    fs::write(&path, "{").expect("malformed fixture");
    assert!(check().is_err());
    for (key, value, reason) in [
        ("version", serde_json::json!("wrong"), "version"),
        ("ready_ms", serde_json::json!(0), "invalid latency"),
        ("ready_ms", serde_json::json!(-1), "invalid latency"),
        ("ready_us", serde_json::json!(0), "invalid latency"),
    ] {
        let mut record = fixture("linux");
        record[key] = value;
        fs::write(&path, record.to_string()).expect("invalid fixture");
        assert!(check().unwrap_err().contains(reason));
    }

    if let Some(dir) = std::env::var_os("MIDWAY_STARTUP_LATENCY_DIR") {
        let ver = VERSION;
        let [linux, macos, windows] = summarize_dir(&PathBuf::from(dir), ver)
            .unwrap_or_else(|err| panic!("startup_latency summary: {err}"));
        eprintln!(
            "startup_latency summary version={ver} linux_ms={:.3} macos_ms={:.3} windows_ms={:.3} linux_us={} macos_us={} windows_us={}",
            linux.ready_ms,
            macos.ready_ms,
            windows.ready_ms,
            linux.ready_us,
            macos.ready_us,
            windows.ready_us
        );
    }
}
