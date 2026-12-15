use midway_runtime::{CancelFlag, FakeRuntime, PtyError, RuntimeCapability, RuntimeCaps};

fn pty_runtime() -> FakeRuntime {
    FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Pty))
}

fn assert_pty_code(error: &PtyError, code: &str) {
    let midway_error = error.midway_error();
    let details = midway_error.details();
    assert_eq!(details.code, code);
    assert_eq!(details.exit_code, 30);
    assert!(!details.retryable);
}

fn assert_idle(runtime: &FakeRuntime) {
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
}

#[test]
fn attach_resize_close_round_trip() {
    let mut runtime = pty_runtime();
    let attached = runtime
        .attach(80, 24, CancelFlag::proceed())
        .expect("attach 80x24");
    assert_eq!((attached.cols, attached.rows), (80, 24));
    assert_eq!(runtime.pty_session_count(), 1);
    let read = runtime.pty_size().expect("read 80x24");
    assert_eq!((read.cols, read.rows), (80, 24));

    let resized = runtime
        .resize(40, 20, CancelFlag::proceed())
        .expect("resize 40x20");
    assert_eq!((resized.cols, resized.rows), (40, 20));
    let read = runtime.pty_size().expect("read 40x20");
    assert_eq!((read.cols, read.rows), (40, 20));
    assert_eq!(runtime.pty_session_count(), 1);
    assert_idle(&runtime);

    runtime.close(CancelFlag::proceed()).expect("close");
    assert_eq!(runtime.pty_session_count(), 0);
    assert_idle(&runtime);
}

#[test]
fn zero_or_513_stores_nothing() {
    let mut cols_zero = pty_runtime();
    let error = cols_zero
        .attach(0, 24, CancelFlag::proceed())
        .expect_err("cols 0");
    assert!(matches!(error, PtyError::Invalid));
    assert_pty_code(&error, "MW-RT-006");
    assert_eq!(cols_zero.pty_session_count(), 0);

    let mut rows_zero = pty_runtime();
    let error = rows_zero
        .attach(80, 0, CancelFlag::proceed())
        .expect_err("rows 0");
    assert!(matches!(error, PtyError::Invalid));
    assert_eq!(rows_zero.pty_session_count(), 0);

    let mut cols_over = pty_runtime();
    let error = cols_over
        .attach(513, 24, CancelFlag::proceed())
        .expect_err("cols 513");
    assert!(matches!(error, PtyError::Invalid));
    assert_pty_code(&error, "MW-RT-006");
    assert_eq!(cols_over.pty_session_count(), 0);

    let mut rows_over = pty_runtime();
    let error = rows_over
        .attach(80, 513, CancelFlag::proceed())
        .expect_err("rows 513");
    assert!(matches!(error, PtyError::Invalid));
    assert_eq!(rows_over.pty_session_count(), 0);
    assert_idle(&rows_over);
}

#[test]
fn exact_max_reads_512() {
    let mut runtime = pty_runtime();
    let size = runtime
        .attach(512, 512, CancelFlag::proceed())
        .expect("512x512");
    assert_eq!((size.cols, size.rows), (512, 512));
    let read = runtime.pty_size().expect("read 512");
    assert_eq!((read.cols, read.rows), (512, 512));
    assert_eq!(runtime.pty_session_count(), 1);
    assert_idle(&runtime);
}

#[test]
fn cancel_of_zero_size_stores_nothing() {
    let mut runtime = pty_runtime();
    let error = runtime
        .attach(0, 24, CancelFlag::cancelled())
        .expect_err("cancelled");
    assert!(matches!(error, PtyError::Cancelled));
    assert_pty_code(&error, "MW-RT-004");
    assert_eq!(runtime.pty_session_count(), 0);
    assert_idle(&runtime);
}

#[test]
fn missing_pty_capability_rejects_before_the_size() {
    let mut runtime = FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Containers));
    let error = runtime
        .attach(0, 24, CancelFlag::proceed())
        .expect_err("pty undeclared");
    assert!(matches!(error, PtyError::CapabilityUndeclared));
    assert_pty_code(&error, "MW-RT-001");
    assert_eq!(runtime.pty_session_count(), 0);
    assert_idle(&runtime);
}
