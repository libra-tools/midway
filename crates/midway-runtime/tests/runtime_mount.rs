use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use midway_runtime::{CancelFlag, FakeRuntime, MountError, RuntimeCapability, RuntimeCaps};

static NEXT_SCRATCH: AtomicU64 = AtomicU64::new(0);

struct Scratch {
    path: PathBuf,
}

impl Scratch {
    fn new(name: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time after Unix epoch")
            .as_nanos();
        let sequence = NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "midway-mount-{name}-{}-{nonce}-{sequence}",
            process::id()
        ));
        fs::create_dir(&path).expect("create scratch directory");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn mount_runtime() -> FakeRuntime {
    FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Mount))
}

fn assert_mount_code(error: &MountError, code: &str) {
    let midway_error = error.midway_error();
    let details = midway_error.details();
    assert_eq!(details.code, code);
    assert_eq!(details.exit_code, 30);
    assert!(!details.retryable);
}

fn assert_no_mount(runtime: &FakeRuntime) {
    assert_eq!(runtime.mount_count(), 0);
    assert_eq!(runtime.mount_syscalls(), 0);
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
}

#[test]
fn absolute_path_inside_root_records_one_and_zero_syscalls() {
    let scratch = Scratch::new("inside");
    let root = scratch.path().join("root");
    let child = root.join("child");
    fs::create_dir(&root).expect("create allowed root");
    fs::create_dir(&child).expect("create child directory");

    let mut runtime = mount_runtime();
    runtime
        .mount(&root, &child, CancelFlag::proceed())
        .expect("mount absolute child path");

    assert_eq!(runtime.mount_count(), 1);
    assert_eq!(runtime.mount_syscalls(), 0);
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
}

#[test]
fn parent_dir_escape_returns_mw_rt_007() {
    let scratch = Scratch::new("parent-escape");
    let root = scratch.path().join("root");
    fs::create_dir(&root).expect("create allowed root");
    let requested = root.join("..").join("outside");

    let mut runtime = mount_runtime();
    let error = runtime
        .mount(&root, &requested, CancelFlag::proceed())
        .expect_err("parent directory escape");

    assert!(matches!(error, MountError::PathEscaped));
    assert_mount_code(&error, "MW-RT-007");
    assert_no_mount(&runtime);
}

#[cfg(unix)]
#[test]
fn symlink_outside_root_returns_mw_rt_007() {
    let scratch = Scratch::new("unix-symlink");
    let root = scratch.path().join("root");
    let outside = scratch.path().join("outside");
    fs::create_dir(&root).expect("create allowed root");
    fs::create_dir(&outside).expect("create outside directory");
    let link = root.join("link");
    std::os::unix::fs::symlink(&outside, &link).expect("create Unix directory symlink");

    assert_symlink_escape(&root, &link, &outside);
}

#[cfg(windows)]
#[test]
fn symlink_outside_root_returns_mw_rt_007() {
    let scratch = Scratch::new("windows-symlink");
    let root = scratch.path().join("root");
    let outside = scratch.path().join("outside");
    fs::create_dir(&root).expect("create allowed root");
    fs::create_dir(&outside).expect("create outside directory");
    let link = root.join("link");
    std::os::windows::fs::symlink_dir(&outside, &link).expect("create Windows directory symlink");

    assert_symlink_escape(&root, &link, &outside);
}

#[cfg(any(unix, windows))]
fn assert_symlink_escape(root: &Path, link: &Path, outside: &Path) {
    let before: Vec<PathBuf> = fs::read_dir(outside)
        .expect("read outside directory before mount")
        .map(|entry| entry.expect("read outside entry before mount").path())
        .collect();
    let mut runtime = mount_runtime();
    let error = runtime
        .mount(root, link, CancelFlag::proceed())
        .expect_err("symlink outside allowed root");
    let after: Vec<PathBuf> = fs::read_dir(outside)
        .expect("read outside directory after mount")
        .map(|entry| entry.expect("read outside entry after mount").path())
        .collect();

    assert!(matches!(error, MountError::PathEscaped));
    assert_mount_code(&error, "MW-RT-007");
    assert_eq!(runtime.mount_count(), 0);
    assert_eq!(runtime.mount_syscalls(), 0);
    assert_eq!(before, after);
}

#[test]
fn capability_off_returns_mw_rt_001() {
    let scratch = Scratch::new("capability-off");
    let root = scratch.path().join("root");
    fs::create_dir(&root).expect("create allowed root");
    let requested = root.join("..").join("outside");

    let mut runtime = FakeRuntime::new(RuntimeCaps::none());
    let error = runtime
        .mount(&root, &requested, CancelFlag::proceed())
        .expect_err("undeclared mount capability");

    assert!(matches!(error, MountError::CapabilityUndeclared));
    assert_mount_code(&error, "MW-RT-001");
    assert_no_mount(&runtime);
}

#[test]
fn cancel_before_commit_returns_mw_rt_004() {
    let scratch = Scratch::new("cancelled");
    let root = scratch.path().join("root");
    let child = root.join("child");
    fs::create_dir(&root).expect("create allowed root");
    fs::create_dir(&child).expect("create child directory");

    let mut runtime = mount_runtime();
    let error = runtime
        .mount(&root, &child, CancelFlag::cancelled())
        .expect_err("cancel inside allowed root");
    assert!(matches!(error, MountError::Cancelled));
    assert_mount_code(&error, "MW-RT-004");

    let requested = root.join("..").join("outside");
    let error = runtime
        .mount(&root, &requested, CancelFlag::cancelled())
        .expect_err("cancel before path confinement");
    assert!(matches!(error, MountError::Cancelled));
    assert_mount_code(&error, "MW-RT-004");
    assert_no_mount(&runtime);
}
