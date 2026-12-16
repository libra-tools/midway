use midway_runtime::{
    CancelFlag, FakeRuntime, HealthError, HealthStatus, RuntimeCapability, RuntimeCaps,
};

fn assert_health_code(error: &HealthError, code: &str) {
    let midway_error = error.midway_error();
    let details = midway_error.details();
    assert_eq!(details.code, code);
    assert_eq!(details.exit_code, 30);
    assert!(!details.retryable);
}

#[test]
fn healthy_status_reads_back_with_zero_probes_started() {
    let mut runtime = FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Health));

    runtime
        .set_health(HealthStatus::Healthy, CancelFlag::proceed())
        .expect("set health");

    assert_eq!(
        runtime.health().expect("read health"),
        Some(HealthStatus::Healthy)
    );
    assert_eq!(runtime.status().probes_started, 0);
    assert_eq!(runtime.status().resources, 0);
}

#[test]
fn capability_off_returns_mw_rt_001_and_keeps_none() {
    let mut runtime = FakeRuntime::new(RuntimeCaps::none());

    let error = runtime
        .set_health(HealthStatus::Healthy, CancelFlag::proceed())
        .expect_err("set health without capability");
    assert!(matches!(error, HealthError::CapabilityUndeclared));
    assert_health_code(&error, "MW-RT-001");
    assert_eq!(runtime.stored_health(), None);
    assert_eq!(runtime.status().probes_started, 0);

    let error = runtime
        .health()
        .expect_err("read health without capability");
    assert!(matches!(error, HealthError::CapabilityUndeclared));
    assert_health_code(&error, "MW-RT-001");
}

#[test]
fn cancel_before_commit_returns_mw_rt_004_and_keeps_none() {
    let mut runtime = FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Health));

    let error = runtime
        .set_health(HealthStatus::Healthy, CancelFlag::cancelled())
        .expect_err("cancelled set health");
    assert!(matches!(error, HealthError::Cancelled));
    assert_health_code(&error, "MW-RT-004");
    assert_eq!(runtime.stored_health(), None);
    assert_eq!(runtime.health().expect("read health"), None);
    assert_eq!(runtime.status().probes_started, 0);
}
