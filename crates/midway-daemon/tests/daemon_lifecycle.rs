use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use midway_core::{ErrorCode, MidwayError, MidwayPaths};
use midway_daemon::{DaemonClient, DaemonReply, InstanceRecord, ServeOptions, ServerHandle, serve};
use serde_json::{Value, json};
use tempfile::TempDir;

const DEADLINE: Duration = Duration::from_secs(8);
const CHILD_ROOT: &str = "FB17_CHILD_HOME";

fn paths(root: &std::path::Path) -> MidwayPaths {
    let name = root.file_name().unwrap().to_str().unwrap();
    MidwayPaths::isolated_for_test(root, name).unwrap()
}

fn fixture() -> (TempDir, MidwayPaths) {
    #[cfg(unix)]
    let root = TempDir::new_in("/tmp").unwrap();
    #[cfg(windows)]
    let root = TempDir::new().unwrap();
    let paths = paths(root.path());
    (root, paths)
}

fn start(paths: &MidwayPaths) -> ServerHandle {
    let server = serve(paths, ServeOptions::new()).unwrap();
    server.wait_ready(DEADLINE).unwrap();
    server
}

fn status(client: &mut DaemonClient, pid: u32, endpoint: &str) {
    assert_eq!(
        client.query_status("fb17-status", 1).unwrap(),
        DaemonReply::Status {
            protocol_version: 1,
            pid,
            endpoint: endpoint.to_owned(),
            ready: true,
        }
    );
}

fn record(paths: &MidwayPaths) -> InstanceRecord {
    serde_json::from_slice(&fs::read(InstanceRecord::path(paths)).unwrap()).unwrap()
}

fn refused(paths: &MidwayPaths) {
    let paths = paths.clone();
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || tx.send(serve(&paths, ServeOptions::new())).unwrap());
    let error = rx
        .recv_timeout(DEADLINE)
        .expect("bounded contention")
        .unwrap_err();
    assert_eq!(
        MidwayError::from(error).details().code,
        ErrorCode::PeerDeniedOrConflict.entry().code
    );
    worker.join().unwrap();
}

#[cfg(unix)]
fn socket_id(paths: &MidwayPaths) -> (u64, u64) {
    use std::os::unix::fs::{FileTypeExt, MetadataExt};
    let m = fs::symlink_metadata(&paths.socket_path).unwrap();
    assert!(m.file_type().is_socket());
    (m.dev(), m.ino())
}

// Re-enter a named libtest case in an independent process. EOF on the control
// pipe releases the child if its parent exits unexpectedly.
fn child_mode() -> bool {
    let Some(root) = std::env::var_os(CHILD_ROOT) else {
        return false;
    };
    let paths = paths(std::path::Path::new(&root));
    let _server = start(&paths);
    println!("FB17_READY");
    std::io::stdout().flush().unwrap();
    std::io::stdin().read_exact(&mut [0]).ok();
    true
}

struct ChildDaemon(Child);

impl ChildDaemon {
    fn spawn(paths: &MidwayPaths) -> Self {
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "stale", "--nocapture"])
            .env(CHILD_ROOT, &paths.home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut child = Self(child);
        let output = child.0.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if line.ends_with("FB17_READY") {
                    let _ = tx.send(());
                    break;
                }
            }
        });
        rx.recv_timeout(DEADLINE).expect("child ready");
        child
    }

    fn crash(mut self) {
        self.0.kill().unwrap();
        self.0.wait().unwrap();
    }
}

impl Drop for ChildDaemon {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(target_os = "macos")]
fn native_start(pid: u32) -> Value {
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::uninit();
    let size = size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: exact typed buffer for PROC_PIDTBSDINFO, initialized on full return.
    assert_eq!(
        unsafe {
            libc::proc_pidinfo(
                pid as i32,
                libc::PROC_PIDTBSDINFO,
                0,
                info.as_mut_ptr().cast(),
                size,
            )
        },
        size
    );
    let info = unsafe { info.assume_init() };
    assert_eq!(info.pbi_pid, pid);
    json!({"seconds": info.pbi_start_tvsec, "microseconds": info.pbi_start_tvusec})
}

#[cfg(target_os = "linux")]
fn native_start(pid: u32) -> Value {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
    let (_, fields) = stat.rsplit_once(')').unwrap();
    let ticks = fields
        .split_whitespace()
        .nth(19)
        .unwrap()
        .parse::<u64>()
        .unwrap();
    json!({"ticks": ticks, "boot_id": fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap().trim()})
}

#[cfg(windows)]
fn native_start(pid: u32) -> Value {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{
        GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    assert!(!raw.is_null());
    let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
    let [mut start, mut end, mut kernel, mut user] = [FILETIME::default(); 4];
    assert_ne!(
        unsafe {
            GetProcessTimes(
                handle.as_raw_handle(),
                &raw mut start,
                &raw mut end,
                &raw mut kernel,
                &raw mut user,
            )
        },
        0
    );
    json!({"filetime": (u64::from(start.dwHighDateTime) << 32) | u64::from(start.dwLowDateTime)})
}

#[test]
fn pid() {
    let (_root, paths) = fixture();
    let server = start(&paths);
    let r = record(&paths);
    assert_eq!(r.pid, std::process::id());
    assert_eq!(
        serde_json::to_value(r.start_id).unwrap(),
        native_start(r.pid)
    );
    assert_eq!(r.endpoint.to_str().unwrap(), server.endpoint());
    server.shutdown().unwrap();
    let path = InstanceRecord::path(&paths);
    assert!(!path.try_exists().unwrap());
    assert!(path.with_file_name("midway.lock").is_file());

    // A replaced PID/start token must also prevent shutdown from removing either artifact.
    let server = start(&paths);
    let mut replaced = serde_json::to_value(record(&paths)).unwrap();
    change_start(&mut replaced);
    let bytes = serde_json::to_vec(&replaced).unwrap();
    fs::write(&path, &bytes).unwrap();
    assert_eq!(
        MidwayError::from(server.shutdown().unwrap_err())
            .details()
            .code,
        "MW-IPC-005"
    );
    assert_eq!(fs::read(path).unwrap(), bytes);
    #[cfg(unix)]
    socket_id(&paths);
}

#[test]
fn socket() {
    let (_root, paths) = fixture();
    let server = start(&paths);
    #[cfg(unix)]
    socket_id(&paths);
    server.shutdown().unwrap();
    #[cfg(unix)]
    assert!(!paths.socket_path.try_exists().unwrap());
    #[cfg(windows)]
    assert!(DaemonClient::connect(&paths).is_err());
    drop(start(&paths));
    assert!(!InstanceRecord::path(&paths).try_exists().unwrap());
    #[cfg(unix)]
    assert!(!paths.socket_path.try_exists().unwrap());
    #[cfg(unix)]
    {
        use std::os::unix::net::UnixListener;
        let server = start(&paths);
        let record_path = InstanceRecord::path(&paths);
        let bytes = fs::read(&record_path).unwrap();
        fs::remove_file(&paths.socket_path).unwrap();
        let replacement = UnixListener::bind(&paths.socket_path).unwrap();
        let replaced_id = socket_id(&paths);
        assert_eq!(
            MidwayError::from(server.shutdown().unwrap_err())
                .details()
                .code,
            "MW-IPC-005"
        );
        assert_eq!(socket_id(&paths), replaced_id);
        assert_eq!(fs::read(record_path).unwrap(), bytes);
        drop(replacement);
    }
}

#[test]
fn stale() {
    if child_mode() {
        return;
    }
    let (_root, paths) = fixture();
    let child = ChildDaemon::spawn(&paths);
    let before = record(&paths);
    assert_eq!(before.pid, child.0.id());
    #[cfg(unix)]
    let inode = socket_id(&paths);
    child.crash();
    assert_eq!(before, record(&paths));
    #[cfg(unix)]
    assert_eq!(inode, socket_id(&paths));
    let pid_path = InstanceRecord::path(&paths);
    let bytes = fs::read(&pid_path).unwrap();
    let mut foreign = serde_json::to_value(&before).unwrap();
    foreign["owner"] = json!("another owner");
    for invalid in [serde_json::to_vec(&foreign).unwrap(), b"{".to_vec()] {
        fs::write(&pid_path, &invalid).unwrap();
        refused(&paths);
        assert_eq!(fs::read(&pid_path).unwrap(), invalid);
        #[cfg(unix)]
        assert_eq!(inode, socket_id(&paths));
    }
    fs::write(&pid_path, &bytes).unwrap();
    #[cfg(windows)]
    {
        let incumbent =
            midway_daemon::transport::windows::NamedPipeListener::create(&paths).unwrap();
        refused(&paths);
        assert_eq!(fs::read(&pid_path).unwrap(), bytes);
        drop(incumbent);
    }
    #[cfg(unix)]
    {
        use std::os::unix::{fs::symlink, net::UnixListener};
        let saved = paths.home.join("saved.sock");
        fs::rename(&paths.socket_path, &saved).unwrap();
        symlink(&saved, &paths.socket_path).unwrap();
        refused(&paths);
        assert_eq!(fs::read_link(&paths.socket_path).unwrap(), saved);
        fs::remove_file(&paths.socket_path).unwrap();
        let incumbent = UnixListener::bind(&paths.socket_path).unwrap();
        let (device, inode) = socket_id(&paths);
        let mut active = serde_json::to_value(&before).unwrap();
        active["socket"] = json!({"device": device, "inode": inode});
        fs::write(&pid_path, serde_json::to_vec(&active).unwrap()).unwrap();
        refused(&paths);
        assert_eq!(socket_id(&paths), (device, inode));
        assert_eq!(serde_json::to_value(record(&paths)).unwrap(), active);
        drop(incumbent);
        fs::remove_file(&paths.socket_path).unwrap();
        fs::rename(saved, &paths.socket_path).unwrap();
        fs::write(&pid_path, &bytes).unwrap();
    }
    let server = start(&paths);
    let after = record(&paths);
    assert_eq!(after.pid, server.pid());
    assert_ne!(after.pid, before.pid);
    assert_eq!(
        serde_json::to_value(after.start_id).unwrap(),
        native_start(server.pid())
    );
    status(
        &mut DaemonClient::connect(&paths).unwrap(),
        server.pid(),
        server.endpoint(),
    );
    server.shutdown().unwrap();
}

#[test]
fn conflict() {
    let (_root, paths) = fixture();
    let child = ChildDaemon::spawn(&paths);
    refused(&paths);
    let endpoint = record(&paths).endpoint;
    status(
        &mut DaemonClient::connect(&paths).unwrap(),
        child.0.id(),
        endpoint.to_str().unwrap(),
    );
}

#[test]
fn identity() {
    let (_root, paths) = fixture();
    let server = start(&paths);
    let path = InstanceRecord::path(&paths);
    let original = fs::read(&path).unwrap();
    #[cfg(unix)]
    let inode = socket_id(&paths);
    let mut connection = DaemonClient::connect(&paths).unwrap();
    status(&mut connection, server.pid(), server.endpoint());
    refused(&paths);
    assert_eq!(fs::read(path).unwrap(), original);
    #[cfg(unix)]
    assert_eq!(socket_id(&paths), inode);
    status(&mut connection, server.pid(), server.endpoint());
    status(
        &mut DaemonClient::connect(&paths).unwrap(),
        server.pid(),
        server.endpoint(),
    );
    server.shutdown().unwrap();
}

fn change_start(record: &mut Value) {
    #[cfg(target_os = "macos")]
    let field = "seconds";
    #[cfg(target_os = "linux")]
    let field = "ticks";
    #[cfg(windows)]
    let field = "filetime";
    let value = record["start_id"][field].as_u64().unwrap();
    record["start_id"][field] = json!(value + 1);
}

#[test]
fn reuse() {
    let (_root, paths) = fixture();
    ChildDaemon::spawn(&paths).crash();
    let (_live_root, live_paths) = fixture();
    let mut live = ChildDaemon::spawn(&live_paths);
    let pid = live.0.id();
    let path = InstanceRecord::path(&paths);
    let mut previous = serde_json::to_value(record(&paths)).unwrap();
    previous["pid"] = json!(pid);
    previous["start_id"] = native_start(pid);
    #[cfg(unix)]
    let inode = socket_id(&paths);
    // Exercise both lock-free live cases using an independently serving process.
    for reused in [false, true] {
        if reused {
            change_start(&mut previous);
        }
        let bytes = serde_json::to_vec(&previous).unwrap();
        fs::write(&path, &bytes).unwrap();
        refused(&paths);
        assert_eq!(fs::read(&path).unwrap(), bytes);
        #[cfg(unix)]
        assert_eq!(socket_id(&paths), inode);
        assert!(live.0.try_wait().unwrap().is_none());
        status(
            &mut DaemonClient::connect(&live_paths).unwrap(),
            pid,
            record(&live_paths).endpoint.to_str().unwrap(),
        );
    }
}
