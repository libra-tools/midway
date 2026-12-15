use midway_runtime::{CancelFlag, ExecError, FakeRuntime, RuntimeCapability, RuntimeCaps};

fn exec_runtime() -> FakeRuntime {
    FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Exec))
}

fn assert_exec_code(error: &ExecError, code: &str) {
    let midway_error = error.midway_error();
    let details = midway_error.details();
    assert_eq!(details.code, code);
    assert_eq!(details.exit_code, 30);
    assert!(!details.retryable);
}

#[test]
fn four_byte_stdout_commits_exit_zero() {
    let mut runtime = exec_runtime();
    let outcome = runtime
        .exec(b"abcd", CancelFlag::proceed())
        .expect("four byte stdout");
    assert_eq!(outcome.exit_code, 0);
    assert_eq!(runtime.exec_success_count(), 1);
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
}

#[test]
fn exact_limit_commits_and_one_past_limit_stores_nothing() {
    let mut at_limit = exec_runtime();
    let exact = vec![0_u8; 65_536];
    let outcome = at_limit
        .exec(&exact, CancelFlag::proceed())
        .expect("65536 bytes");
    assert_eq!(outcome.exit_code, 0);
    assert_eq!(at_limit.exec_success_count(), 1);
    assert_eq!(at_limit.status().resources, 0);
    assert_eq!(at_limit.status().probes_started, 0);

    let mut over_limit = exec_runtime();
    let over = vec![0_u8; 65_537];
    let error = over_limit
        .exec(&over, CancelFlag::proceed())
        .expect_err("65537 bytes");
    assert!(matches!(error, ExecError::OutputTooLarge));
    assert_exec_code(&error, "MW-RT-005");
    assert_eq!(over_limit.exec_success_count(), 0);
    assert_eq!(over_limit.status().resources, 0);
    assert_eq!(over_limit.status().probes_started, 0);
}

#[test]
fn cancel_of_over_limit_output_stores_nothing() {
    let mut runtime = exec_runtime();
    let over = vec![0_u8; 65_537];
    let error = runtime
        .exec(&over, CancelFlag::cancelled())
        .expect_err("cancelled");
    assert!(matches!(error, ExecError::Cancelled));
    assert_exec_code(&error, "MW-RT-004");
    assert_eq!(runtime.exec_success_count(), 0);
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
}

#[test]
fn missing_exec_capability_rejects_before_the_limit() {
    let mut runtime = FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Containers));
    let over = vec![0_u8; 65_537];
    let error = runtime
        .exec(&over, CancelFlag::proceed())
        .expect_err("exec undeclared");
    assert!(matches!(error, ExecError::CapabilityUndeclared));
    assert_exec_code(&error, "MW-RT-001");
    assert_eq!(runtime.exec_success_count(), 0);
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
}
