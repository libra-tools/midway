use midway_runtime::{CancelFlag, FakeRuntime, NetworkError, RuntimeCapability, RuntimeCaps};

fn network_runtime() -> FakeRuntime {
    FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Network))
}

fn assert_network_code(error: &NetworkError, code: &str) {
    let midway_error = error.midway_error();
    let details = midway_error.details();
    assert_eq!(details.code, code);
    assert_eq!(details.exit_code, 30);
    assert!(!details.retryable);
}

#[test]
fn same_project_second_reserve_returns_mw_rt_010() {
    let mut runtime = network_runtime();
    runtime
        .reserve_network("alpha", "backend", CancelFlag::proceed())
        .expect("first alpha network reservation");

    assert_eq!(runtime.network_count(), 1);
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);

    let error = runtime
        .reserve_network("alpha", "backend", CancelFlag::proceed())
        .expect_err("same-project duplicate network reservation");
    assert!(matches!(error, NetworkError::InvalidOrConflict));
    assert_network_code(&error, "MW-RT-010");
    assert_eq!(runtime.network_count(), 1);

    runtime
        .reserve_network("beta", "backend", CancelFlag::proceed())
        .expect("different-project network reservation");
    assert_eq!(runtime.network_count(), 2);
}

#[test]
fn empty_network_name_returns_mw_rt_010() {
    let mut runtime = network_runtime();
    let error = runtime
        .reserve_network("alpha", "", CancelFlag::proceed())
        .expect_err("empty network name");
    assert!(matches!(error, NetworkError::InvalidOrConflict));
    assert_network_code(&error, "MW-RT-010");

    let error = runtime
        .reserve_network("alpha", "   ", CancelFlag::proceed())
        .expect_err("whitespace-only network name");
    assert!(matches!(error, NetworkError::InvalidOrConflict));
    assert_network_code(&error, "MW-RT-010");
    assert_eq!(runtime.network_count(), 0);
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
}

#[test]
fn capability_off_returns_mw_rt_001() {
    let mut runtime = FakeRuntime::new(RuntimeCaps::none());
    let error = runtime
        .reserve_network("alpha", "", CancelFlag::proceed())
        .expect_err("undeclared network capability");

    assert!(matches!(error, NetworkError::CapabilityUndeclared));
    assert_network_code(&error, "MW-RT-001");
    assert_eq!(runtime.network_count(), 0);
}

#[test]
fn cancel_before_commit_returns_mw_rt_004() {
    let mut runtime = network_runtime();
    let error = runtime
        .reserve_network("alpha", "backend", CancelFlag::cancelled())
        .expect_err("cancel valid network reservation");
    assert!(matches!(error, NetworkError::Cancelled));
    assert_network_code(&error, "MW-RT-004");

    let error = runtime
        .reserve_network("alpha", "", CancelFlag::cancelled())
        .expect_err("cancel before empty-name validation");
    assert!(matches!(error, NetworkError::Cancelled));
    assert_network_code(&error, "MW-RT-004");
    assert_eq!(runtime.network_count(), 0);
}
