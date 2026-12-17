use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use midway_core::MidwayError;
use midway_runtime::{
    CancelFlag, FakeRuntime, MountError, MountRecord, NetworkError, NetworkRecord, PortBinding,
    PortError, PtyError, PtySize, RuntimeAdapter, RuntimeCapability, RuntimeCaps,
};

type TestResult = Result<(), Box<dyn Error>>;

static NEXT_SCRATCH: AtomicU64 = AtomicU64::new(0);

/// Unique directory under the system temp directory, removed on drop.
struct Scratch {
    path: PathBuf,
}

impl Scratch {
    fn new(name: &str) -> Result<Self, Box<dyn Error>> {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let sequence = NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "midway-adapter-ext-{name}-{}-{nonce}-{sequence}",
            process::id()
        ));
        fs::create_dir(&path)?;
        Ok(Self { path })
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

fn runtime_with(capability: RuntimeCapability) -> FakeRuntime {
    FakeRuntime::new(RuntimeCaps::none().with(capability))
}

fn assert_runtime_code(error: &MidwayError, code: &str) {
    let details = error.details();
    assert_eq!(details.code, code);
    assert_eq!(details.exit_code, 30);
    assert!(!details.retryable);
}

// The helpers below only know `R: RuntimeAdapter`, so every call goes through the
// trait and cannot resolve to an inherent `FakeRuntime` method.

/// Compiles only while each method has exactly this signature.
fn pin_ext_signatures<R: RuntimeAdapter>() {
    let _: fn(&mut R, u16, u16, CancelFlag) -> Result<PtySize, PtyError> = R::attach;
    let _: fn(&mut R, u16, u16, CancelFlag) -> Result<PtySize, PtyError> = R::resize;
    let _: fn(&R) -> Result<PtySize, PtyError> = R::pty_size;
    let _: fn(&mut R, CancelFlag) -> Result<(), PtyError> = R::close;
    let _: fn(&mut R, &Path, &Path, CancelFlag) -> Result<MountRecord, MountError> = R::mount;
    let _: fn(&mut R, &str, u16, CancelFlag) -> Result<PortBinding, PortError> = R::bind_port;
    let _: fn(&mut R, &str, &str, CancelFlag) -> Result<NetworkRecord, NetworkError> =
        R::reserve_network;
}

fn attach_default<R: RuntimeAdapter>(runtime: &mut R) -> TestResult {
    let expected = PtySize { cols: 80, rows: 24 };
    assert_eq!(runtime.attach(80, 24, CancelFlag::proceed())?, expected);
    assert_eq!(runtime.pty_size()?, expected);
    Ok(())
}

fn check_resize<R: RuntimeAdapter>(runtime: &mut R) -> TestResult {
    attach_default(runtime)?;
    let expected = PtySize {
        cols: 120,
        rows: 40,
    };
    assert_eq!(runtime.resize(120, 40, CancelFlag::proceed())?, expected);
    assert_eq!(runtime.pty_size()?, expected);
    Ok(())
}

fn check_close<R: RuntimeAdapter>(runtime: &mut R) -> TestResult {
    attach_default(runtime)?;
    runtime.close(CancelFlag::proceed())?;
    Ok(())
}

fn check_size_after_close<R: RuntimeAdapter>(runtime: &mut R) -> TestResult {
    attach_default(runtime)?;
    runtime.close(CancelFlag::proceed())?;
    let Err(error) = runtime.pty_size() else {
        return Err("pty_size returned a closed session".into());
    };
    assert!(matches!(error, PtyError::Invalid));
    assert_runtime_code(&error.midway_error(), "MW-RT-006");
    Ok(())
}

fn check_mount<R: RuntimeAdapter>(runtime: &mut R) -> TestResult {
    let scratch = Scratch::new("mount")?;
    let allowed_root = scratch.path();
    let requested = allowed_root.join("child");
    fs::create_dir(&requested)?;

    let record = runtime.mount(allowed_root, &requested, CancelFlag::proceed())?;
    // The temp directory may itself be a symlink, so compare resolved paths.
    let root = fs::canonicalize(allowed_root)?;
    assert_eq!(record.path, fs::canonicalize(&requested)?);
    assert_eq!(record.path, root.join("child"));
    Ok(())
}

fn check_bind_port<R: RuntimeAdapter>(runtime: &mut R) -> TestResult {
    let binding = runtime.bind_port("alpha", 8080, CancelFlag::proceed())?;
    assert_eq!(
        binding,
        PortBinding {
            project: "alpha".to_string(),
            host_port: 8080,
        }
    );
    Ok(())
}

fn check_reserve_network<R: RuntimeAdapter>(runtime: &mut R) -> TestResult {
    let record = runtime.reserve_network("alpha", "front", CancelFlag::proceed())?;
    assert_eq!(
        record,
        NetworkRecord {
            project: "alpha".to_string(),
            name: "front".to_string(),
        }
    );
    Ok(())
}

#[test]
fn generic_attach_stores_pty_size() -> TestResult {
    pin_ext_signatures::<FakeRuntime>();
    attach_default(&mut runtime_with(RuntimeCapability::Pty))
}

#[test]
fn generic_resize_replaces_pty_size() -> TestResult {
    check_resize(&mut runtime_with(RuntimeCapability::Pty))
}

#[test]
fn generic_close_accepts_open_session() -> TestResult {
    check_close(&mut runtime_with(RuntimeCapability::Pty))
}

#[test]
fn generic_pty_size_after_close_returns_code() -> TestResult {
    check_size_after_close(&mut runtime_with(RuntimeCapability::Pty))
}

#[test]
fn generic_mount_returns_canonical_path_inside_root() -> TestResult {
    check_mount(&mut runtime_with(RuntimeCapability::Mount))
}

#[test]
fn generic_bind_port_returns_binding() -> TestResult {
    check_bind_port(&mut runtime_with(RuntimeCapability::Port))
}

#[test]
fn generic_reserve_network_returns_record() -> TestResult {
    check_reserve_network(&mut runtime_with(RuntimeCapability::Network))
}
