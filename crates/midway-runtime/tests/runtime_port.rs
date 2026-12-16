use midway_runtime::{CancelFlag, FakeRuntime, PortError, RuntimeCapability, RuntimeCaps};

fn port_runtime() -> FakeRuntime {
    FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Port))
}

fn assert_port_code(error: &PortError, code: &str) {
    let midway_error = error.midway_error();
    let details = midway_error.details();
    assert_eq!(details.code, code);
    assert_eq!(details.exit_code, 30);
    assert!(!details.retryable);
}

#[test]
fn same_project_second_bind_returns_mw_rt_008() {
    let mut runtime = port_runtime();
    runtime
        .bind_port("alpha", 8080, CancelFlag::proceed())
        .expect("first alpha port binding");

    assert_eq!(runtime.port_binding_count(), 1);
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);

    let error = runtime
        .bind_port("alpha", 8080, CancelFlag::proceed())
        .expect_err("same-project duplicate port binding");
    assert!(matches!(error, PortError::Conflict));
    assert_port_code(&error, "MW-RT-008");
    assert_eq!(runtime.port_binding_count(), 1);

    runtime
        .bind_port("beta", 8080, CancelFlag::proceed())
        .expect("different-project port binding");
    assert_eq!(runtime.port_binding_count(), 2);
}

#[test]
fn zero_host_port_returns_mw_rt_009() {
    let mut runtime = port_runtime();
    let error = runtime
        .bind_port("alpha", 0, CancelFlag::proceed())
        .expect_err("zero host port");

    assert!(matches!(error, PortError::InvalidPort));
    assert_port_code(&error, "MW-RT-009");
    assert_eq!(runtime.port_binding_count(), 0);
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
}

#[test]
fn capability_off_returns_mw_rt_001() {
    let mut runtime = FakeRuntime::new(RuntimeCaps::none());
    let error = runtime
        .bind_port("alpha", 0, CancelFlag::proceed())
        .expect_err("undeclared port capability");

    assert!(matches!(error, PortError::CapabilityUndeclared));
    assert_port_code(&error, "MW-RT-001");
    assert_eq!(runtime.port_binding_count(), 0);
}

#[test]
fn cancel_before_commit_returns_mw_rt_004() {
    let mut runtime = port_runtime();
    let error = runtime
        .bind_port("alpha", 8080, CancelFlag::cancelled())
        .expect_err("cancel valid port binding");
    assert!(matches!(error, PortError::Cancelled));
    assert_port_code(&error, "MW-RT-004");

    let error = runtime
        .bind_port("alpha", 0, CancelFlag::cancelled())
        .expect_err("cancel before zero-port validation");
    assert!(matches!(error, PortError::Cancelled));
    assert_port_code(&error, "MW-RT-004");
    assert_eq!(runtime.port_binding_count(), 0);
}
