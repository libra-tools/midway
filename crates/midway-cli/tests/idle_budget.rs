//! Idle CPU and RSS budget for the current-tree `midway daemon serve` (FB-15).
//!
//! Sampling starts only after the release binary is ready. Cold `cargo build --release`
//! time is excluded from the 120s daemon deadline.

use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use midway_core::MidwayPaths;
use tempfile::TempDir;

const SAMPLE_WINDOW: Duration = Duration::from_secs(60);
const MIN_SAMPLES: u32 = 30;
const TOTAL_DEADLINE: Duration = Duration::from_secs(120);
const SAMPLE_INTERVAL: Duration = Duration::from_millis(1850);
const STARTUP_DEADLINE: Duration = Duration::from_secs(20);
const SHUTDOWN_DEADLINE: Duration = Duration::from_secs(10);
/// Baseline plus 33 intervals of 1.85s: 34 samples across more than 60s.
const TARGET_SAMPLES: u32 = 34;
const CPU_LIMIT_PERCENT: f64 = 0.5;
const RSS_LIMIT_BYTES: u64 = 32 * 1024 * 1024;

struct Fixture {
    _temp: TempDir,
    paths: MidwayPaths,
}

struct ServeChild {
    child: Child,
    line_rx: Receiver<std::io::Result<String>>,
    stderr_rx: Receiver<Vec<u8>>,
    reaped: bool,
}

struct Finished {
    status: ExitStatus,
    stderr: String,
}

#[derive(Clone, Copy, Debug)]
struct ProcSample {
    cpu: Duration,
    rss_bytes: u64,
    peak_rss_bytes: u64,
}

struct Observation {
    samples: u32,
    wall: Duration,
    cpu: Duration,
    peak_rss_bytes: u64,
}

fn run_idle_budget(label: &str) {
    let bin = ensure_release_binary();
    let deadline_start = Instant::now();
    let fixture = make_fixture(label);
    let mut child = spawn_serve(&bin, &fixture.paths);
    let pid = child.read_ready(deadline_start);
    let observation = sample_window(&mut child, pid, deadline_start, label);
    child.signal_graceful();
    let finished = child.finish(SHUTDOWN_DEADLINE);
    let deadline = deadline_start.elapsed();
    let cpu_pct = cpu_percent(observation.cpu, observation.wall);
    let line = format!(
        "idle_budget result label={label} sample_count={} wall_secs={:.6} cpu_secs={:.6} cpu_pct={:.6} peak_rss_bytes={} peak_rss_mib={:.6} deadline_secs={:.6}",
        observation.samples,
        observation.wall.as_secs_f64(),
        observation.cpu.as_secs_f64(),
        cpu_pct,
        observation.peak_rss_bytes,
        mib(observation.peak_rss_bytes),
        deadline.as_secs_f64(),
    );
    eprintln!("{line}");
    assert_eq!(
        finished.status.code(),
        Some(0),
        "{line} graceful shutdown must exit 0, stderr={:?}",
        finished.stderr
    );
    assert!(
        finished.stderr.is_empty(),
        "{line} unexpected stderr: {:?}",
        finished.stderr
    );
    assert!(
        observation.samples >= MIN_SAMPLES,
        "{line} expected at least {MIN_SAMPLES} samples"
    );
    assert!(
        observation.wall >= SAMPLE_WINDOW,
        "{line} expected wall clock of at least {SAMPLE_WINDOW:?}"
    );
    assert!(
        deadline <= TOTAL_DEADLINE,
        "{line} daemon runtime exceeded {TOTAL_DEADLINE:?}"
    );
    assert!(
        cpu_pct < CPU_LIMIT_PERCENT,
        "{line} CPU percent must be < {CPU_LIMIT_PERCENT}"
    );
    assert!(
        observation.peak_rss_bytes < RSS_LIMIT_BYTES,
        "{line} peak RSS must be < {RSS_LIMIT_BYTES} bytes"
    );
}

fn ensure_release_binary() -> PathBuf {
    if let Some(raw) = std::env::var_os("MIDWAY_RELEASE_BIN") {
        let path = PathBuf::from(&raw);
        assert!(
            path.is_file(),
            "MIDWAY_RELEASE_BIN does not exist: {}",
            display_os(&raw)
        );
        assert_release_version(&path);
        return path;
    }

    let workspace = workspace_root();
    let binary = release_binary_path(&target_dir(&workspace));
    let status = Command::new("cargo")
        .current_dir(&workspace)
        .args([
            "build",
            "--release",
            "--locked",
            "-p",
            "midway",
            "--bin",
            "midway",
        ])
        .status()
        .unwrap_or_else(|err| panic!("failed to start cargo build --release: {err}"));
    assert!(
        status.success(),
        "cargo build --release --locked -p midway --bin midway exited {status}"
    );
    assert!(
        binary.is_file(),
        "release binary was not produced at {}",
        binary.display()
    );
    assert_release_version(&binary);
    binary
}

fn assert_release_version(bin: &Path) {
    let output = Command::new(bin)
        .arg("version")
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|err| panic!("failed to execute {}: {err}", bin.display()));
    let stdout = String::from_utf8(output.stdout).expect("midway version stdout is utf-8");
    let stderr = String::from_utf8(output.stderr).expect("midway version stderr is utf-8");
    assert!(
        output.status.success(),
        "midway version failed for {}: status={:?} stdout={stdout:?} stderr={stderr:?}",
        bin.display(),
        output.status
    );
    assert!(
        stderr.is_empty(),
        "midway version wrote stderr for {}: {stderr:?}",
        bin.display()
    );
    let expected = format!("midway {}", env!("CARGO_PKG_VERSION"));
    assert_eq!(
        stdout.trim_end_matches(['\r', '\n']),
        expected,
        "release binary version must match the current tree"
    );
}

fn workspace_root() -> PathBuf {
    for start in [
        PathBuf::from(env!("CARGO_BIN_EXE_midway")),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")),
    ] {
        for ancestor in start.ancestors() {
            if ancestor.join("Cargo.lock").is_file() {
                return ancestor.to_path_buf();
            }
        }
    }
    panic!("workspace root with Cargo.lock was not found");
}

fn target_dir(workspace: &Path) -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(raw) => {
            let path = PathBuf::from(raw);
            if path.is_absolute() {
                path
            } else {
                workspace.join(path)
            }
        }
        None => workspace.join("target"),
    }
}

fn release_binary_path(target_dir: &Path) -> PathBuf {
    let name = if cfg!(windows) {
        "midway.exe"
    } else {
        "midway"
    };
    target_dir.join("release").join(name)
}

fn display_os(value: &OsString) -> String {
    value.to_string_lossy().into_owned()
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

fn spawn_serve(bin: &Path, paths: &MidwayPaths) -> ServeChild {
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

    let mut child = cmd.spawn().expect("spawn midway daemon serve");
    let stdout = child.stdout.take().expect("capture stdout");
    let stderr = child.stderr.take().expect("capture stderr");
    let (line_tx, line_rx) = mpsc::channel();
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    if line_tx.send(Ok(line.clone())).is_err() {
                        break;
                    }
                }
                Err(err) => {
                    let _ = line_tx.send(Err(err));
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
        stderr_rx,
        reaped: false,
    }
}

impl ServeChild {
    fn read_ready(&mut self, deadline_start: Instant) -> u32 {
        let remaining = TOTAL_DEADLINE.saturating_sub(deadline_start.elapsed());
        assert!(
            remaining >= Duration::from_secs(1),
            "startup budget exhausted before readiness ({remaining:?} left)"
        );
        let wait = STARTUP_DEADLINE.min(remaining);
        let line = match self.line_rx.recv_timeout(wait) {
            Ok(Ok(line)) => line,
            Ok(Err(err)) => panic!("failed to read ready line: {err}"),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("timed out waiting {wait:?} for the ready line")
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let status = self.child.try_wait().expect("inspect early exit");
                panic!("daemon closed stdout before ready, status={status:?}");
            }
        };
        let pid = parse_ready_pid(&line);
        assert_eq!(pid, self.child.id(), "ready pid must be the child pid");
        assert!(
            self.child.try_wait().expect("probe liveness").is_none(),
            "daemon exited immediately after ready"
        );
        pid
    }

    fn signal_graceful(&self) {
        signal_graceful(self.child.id());
    }

    fn finish(&mut self, timeout: Duration) -> Finished {
        let status = wait_deadline(&mut self.child, timeout);
        self.reaped = true;
        let stderr = match self.stderr_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(bytes) => String::from_utf8(bytes).expect("stderr utf-8"),
            Err(err) => panic!("stderr was not drained: {err}"),
        };
        Finished { status, stderr }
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
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status,
            Ok(None) => {}
            Err(err) => panic!("failed to wait for daemon: {err}"),
        }
        if started.elapsed() >= timeout {
            let _ = child.kill();
            return child.wait().expect("reap daemon after timeout");
        }
        thread::sleep(Duration::from_millis(20));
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

fn sample_window(
    child: &mut ServeChild,
    pid: u32,
    deadline_start: Instant,
    label: &str,
) -> Observation {
    let started = Instant::now();
    let origin = read_alive(child, pid);
    let mut latest = origin;
    let mut samples = 1u32;
    let mut peak = origin.rss_bytes.max(origin.peak_rss_bytes);
    emit_sample(label, samples, Duration::ZERO, Duration::ZERO, 0.0, peak);
    let mut interval_index = 0u32;
    loop {
        assert!(
            deadline_start.elapsed() <= TOTAL_DEADLINE,
            "exceeded the {TOTAL_DEADLINE:?} deadline during idle sampling"
        );
        if samples >= TARGET_SAMPLES && started.elapsed() >= SAMPLE_WINDOW {
            break;
        }
        assert!(
            samples < 80,
            "idle sampling did not reach {SAMPLE_WINDOW:?} within a bounded sample count"
        );
        interval_index += 1;
        let mut target = started + SAMPLE_INTERVAL * interval_index;
        let now = Instant::now();
        if target <= now {
            target = now + SAMPLE_INTERVAL;
        }
        sleep_until(target, deadline_start);
        latest = read_alive(child, pid);
        samples += 1;
        peak = peak.max(latest.rss_bytes).max(latest.peak_rss_bytes);
        let wall = started.elapsed();
        let cpu = cpu_delta(origin.cpu, latest.cpu);
        let cpu_pct = if wall.is_zero() {
            0.0
        } else {
            cpu_percent(cpu, wall)
        };
        emit_sample(label, samples, wall, cpu, cpu_pct, peak);
    }
    let wall = started.elapsed();
    Observation {
        samples,
        wall,
        cpu: cpu_delta(origin.cpu, latest.cpu),
        peak_rss_bytes: peak,
    }
}

fn read_alive(child: &mut ServeChild, pid: u32) -> ProcSample {
    assert!(
        child
            .child
            .try_wait()
            .expect("probe daemon liveness")
            .is_none(),
        "daemon exited during idle sampling"
    );
    read_proc(pid)
}

fn sleep_until(target: Instant, deadline_start: Instant) {
    let now = Instant::now();
    if now >= target {
        return;
    }
    let slice = target.saturating_duration_since(now);
    let remaining = TOTAL_DEADLINE.saturating_sub(deadline_start.elapsed());
    assert!(
        slice <= remaining,
        "next idle sample would exceed the {TOTAL_DEADLINE:?} deadline (slice={slice:?}, remaining={remaining:?})"
    );
    thread::sleep(slice);
}

fn cpu_delta(origin: Duration, latest: Duration) -> Duration {
    assert!(
        latest >= origin,
        "cpu time went backwards: latest={latest:?} origin={origin:?}"
    );
    latest - origin
}

fn cpu_percent(cpu: Duration, wall: Duration) -> f64 {
    100.0 * cpu.as_secs_f64() / wall.as_secs_f64()
}

fn mib(bytes: u64) -> f64 {
    bytes as f64 / f64::from(1024 * 1024)
}

fn emit_sample(
    label: &str,
    samples: u32,
    wall: Duration,
    cpu: Duration,
    cpu_pct: f64,
    peak_rss_bytes: u64,
) {
    eprintln!(
        "idle_budget sample label={label} sample_count={samples} wall_secs={:.6} cpu_secs={:.6} cpu_pct={:.6} peak_rss_bytes={peak_rss_bytes} peak_rss_mib={:.6}",
        wall.as_secs_f64(),
        cpu.as_secs_f64(),
        cpu_pct,
        mib(peak_rss_bytes),
    );
}

#[cfg(target_os = "macos")]
fn read_proc(pid: u32) -> ProcSample {
    let mut info = std::mem::MaybeUninit::<libc::proc_taskinfo>::zeroed();
    let pid_c = i32::try_from(pid).expect("pid fits in pid_t");
    let size = i32::try_from(std::mem::size_of::<libc::proc_taskinfo>())
        .expect("proc_taskinfo size fits in i32");
    // SAFETY: `info` is a valid writable proc_taskinfo buffer for the duration of the call.
    let wrote = unsafe {
        libc::proc_pidinfo(
            pid_c,
            libc::PROC_PIDTASKINFO,
            0,
            info.as_mut_ptr().cast::<std::ffi::c_void>(),
            size,
        )
    };
    assert_eq!(
        wrote,
        size,
        "proc_pidinfo failed: {}",
        std::io::Error::last_os_error()
    );
    // SAFETY: proc_pidinfo wrote a full proc_taskinfo or we already aborted.
    let info = unsafe { info.assume_init() };
    let ticks = info
        .pti_total_user
        .checked_add(info.pti_total_system)
        .expect("mach cpu ticks fit in u64");
    let rss = info.pti_resident_size;
    ProcSample {
        cpu: mach_ticks_to_duration(ticks),
        rss_bytes: rss,
        peak_rss_bytes: rss,
    }
}

#[cfg(target_os = "macos")]
#[repr(C)]
struct MachTimebaseInfo {
    numer: u32,
    denom: u32,
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn mach_timebase_info(info: *mut MachTimebaseInfo) -> i32;
}

#[cfg(target_os = "macos")]
fn mach_ticks_to_duration(ticks: u64) -> Duration {
    let mut info = MachTimebaseInfo { numer: 0, denom: 0 };
    // SAFETY: `info` is a valid writable mach_timebase_info for the duration of the call.
    let rc = unsafe { mach_timebase_info(&mut info) };
    assert_eq!(rc, 0, "mach_timebase_info returned {rc}");
    assert_ne!(info.denom, 0, "mach timebase denominator is zero");
    let nanos = u128::from(ticks) * u128::from(info.numer) / u128::from(info.denom);
    let nanos = u64::try_from(nanos).expect("mach cpu time fits in u64 nanoseconds");
    Duration::from_nanos(nanos)
}

#[cfg(target_os = "linux")]
fn read_proc(pid: u32) -> ProcSample {
    let stat_path = format!("/proc/{pid}/stat");
    let stat =
        fs::read_to_string(&stat_path).unwrap_or_else(|err| panic!("read {stat_path}: {err}"));
    let status_path = format!("/proc/{pid}/status");
    let status =
        fs::read_to_string(&status_path).unwrap_or_else(|err| panic!("read {status_path}: {err}"));
    let rss = linux_status_bytes(&status, "VmRSS:");
    let hwm = linux_status_bytes(&status, "VmHWM:");
    ProcSample {
        cpu: linux_stat_cpu(&stat),
        rss_bytes: rss,
        peak_rss_bytes: hwm.max(rss),
    }
}

#[cfg(target_os = "linux")]
fn linux_stat_cpu(stat: &str) -> Duration {
    let end = stat
        .rfind(')')
        .unwrap_or_else(|| panic!("stat missing comm: {stat:?}"));
    let fields: Vec<&str> = stat[end + 1..].split_whitespace().collect();
    // After the final `)`, field 0 is state. utime/stime are proc fields 14 and 15.
    assert!(
        fields.len() > 12,
        "truncated /proc stat after comm: {fields:?}"
    );
    let utime: u64 = fields[11]
        .parse()
        .unwrap_or_else(|err| panic!("parse utime: {err}"));
    let stime: u64 = fields[12]
        .parse()
        .unwrap_or_else(|err| panic!("parse stime: {err}"));
    // SAFETY: sysconf reads a process-wide clock constant and has no pointer arguments.
    let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    assert!(hz > 0, "invalid CLK_TCK {hz}");
    duration_from_clock_ticks(
        utime.saturating_add(stime),
        u64::try_from(hz).expect("CLK_TCK fits in u64"),
    )
}

#[cfg(target_os = "linux")]
fn linux_status_bytes(status: &str, key: &str) -> u64 {
    for line in status.lines() {
        let Some(rest) = line.strip_prefix(key) else {
            continue;
        };
        let kb = rest
            .split_whitespace()
            .next()
            .unwrap_or_else(|| panic!("missing value in {line}"));
        let kb: u64 = kb
            .parse()
            .unwrap_or_else(|err| panic!("parse {key} kib: {err}"));
        return kb.saturating_mul(1024);
    }
    panic!("missing {key} in /proc status");
}

#[cfg(target_os = "linux")]
fn duration_from_clock_ticks(ticks: u64, hz: u64) -> Duration {
    let secs = ticks / hz;
    let nanos = ticks % hz * 1_000_000_000 / hz;
    Duration::from_secs(secs) + Duration::from_nanos(nanos)
}

#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy)]
struct ProcessMemoryCounters {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn K32GetProcessMemoryInfo(
        process: windows_sys::Win32::Foundation::HANDLE,
        ppsmemcounters: *mut ProcessMemoryCounters,
        cb: u32,
    ) -> i32;
}

#[cfg(target_os = "windows")]
struct ProcessHandle(windows_sys::Win32::Foundation::HANDLE);

#[cfg(target_os = "windows")]
impl ProcessHandle {
    fn open(pid: u32) -> Self {
        use windows_sys::Win32::System::Threading::{
            OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };
        // SAFETY: OpenProcess borrows no Rust memory; a null handle is checked below.
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        assert!(
            !handle.is_null(),
            "OpenProcess failed: {}",
            std::io::Error::last_os_error()
        );
        Self(handle)
    }
}

#[cfg(target_os = "windows")]
impl Drop for ProcessHandle {
    fn drop(&mut self) {
        if self.0.is_null() {
            return;
        }
        use windows_sys::Win32::Foundation::CloseHandle;
        // SAFETY: the handle was opened by OpenProcess and is closed at most once.
        let closed = unsafe { CloseHandle(self.0) };
        if !std::thread::panicking() {
            assert_ne!(
                closed,
                0,
                "CloseHandle failed: {}",
                std::io::Error::last_os_error()
            );
        }
    }
}

#[cfg(target_os = "windows")]
fn read_proc(pid: u32) -> ProcSample {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::GetProcessTimes;

    let handle = ProcessHandle::open(pid);
    let mut created = FILETIME::default();
    let mut exited = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: the four FILETIME outputs are valid writable locals for the duration of the call.
    let ok =
        unsafe { GetProcessTimes(handle.0, &mut created, &mut exited, &mut kernel, &mut user) };
    assert_ne!(
        ok,
        0,
        "GetProcessTimes failed: {}",
        std::io::Error::last_os_error()
    );
    let mut counters = ProcessMemoryCounters {
        cb: u32::try_from(std::mem::size_of::<ProcessMemoryCounters>())
            .expect("PROCESS_MEMORY_COUNTERS size fits in u32"),
        page_fault_count: 0,
        peak_working_set_size: 0,
        working_set_size: 0,
        quota_peak_paged_pool_usage: 0,
        quota_paged_pool_usage: 0,
        quota_peak_non_paged_pool_usage: 0,
        quota_non_paged_pool_usage: 0,
        pagefile_usage: 0,
        peak_pagefile_usage: 0,
    };
    // SAFETY: `counters` matches PROCESS_MEMORY_COUNTERS and `cb` is its size.
    let mem_ok = unsafe { K32GetProcessMemoryInfo(handle.0, &mut counters, counters.cb) };
    assert_ne!(
        mem_ok,
        0,
        "K32GetProcessMemoryInfo failed: {}",
        std::io::Error::last_os_error()
    );
    let rss = usize_bytes(counters.working_set_size);
    let peak = usize_bytes(counters.peak_working_set_size);
    ProcSample {
        cpu: filetime_cpu(kernel, user),
        rss_bytes: rss,
        peak_rss_bytes: peak.max(rss),
    }
}

#[cfg(target_os = "windows")]
fn filetime_cpu(
    kernel: windows_sys::Win32::Foundation::FILETIME,
    user: windows_sys::Win32::Foundation::FILETIME,
) -> Duration {
    let units = u128::from(filetime_units(kernel)) + u128::from(filetime_units(user));
    let nanos = units * 100;
    Duration::from_nanos(u64::try_from(nanos).expect("process cpu time fits in u64 nanoseconds"))
}

#[cfg(target_os = "windows")]
fn filetime_units(value: windows_sys::Win32::Foundation::FILETIME) -> u64 {
    (u64::from(value.dwHighDateTime) << 32) | u64::from(value.dwLowDateTime)
}

#[cfg(target_os = "windows")]
fn usize_bytes(value: usize) -> u64 {
    u64::try_from(value).expect("process memory counter fits in u64")
}

#[cfg(target_os = "macos")]
#[test]
fn macos_cpu() {
    run_idle_budget("macos_cpu");
}

#[cfg(target_os = "macos")]
#[test]
fn macos_rss() {
    run_idle_budget("macos_rss");
}

#[cfg(target_os = "linux")]
#[test]
fn linux_cpu() {
    run_idle_budget("linux_cpu");
}

#[cfg(target_os = "linux")]
#[test]
fn linux_rss() {
    run_idle_budget("linux_rss");
}

#[cfg(target_os = "windows")]
#[test]
fn windows_cpu() {
    run_idle_budget("windows_cpu");
}

#[cfg(target_os = "windows")]
#[test]
fn windows_rss() {
    run_idle_budget("windows_rss");
}
