use midway_runtime::{
    CancelFlag, FakeRuntime, LogEntry, LogError, LogEvent, RuntimeCapability, RuntimeCaps,
};

fn log_runtime() -> FakeRuntime {
    FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Logs))
}

fn assert_log_code(error: &LogError, code: &str) {
    let midway_error = error.midway_error();
    let details = midway_error.details();
    assert_eq!(details.code, code);
    assert_eq!(details.exit_code, 30);
    assert!(!details.retryable);
}

#[test]
fn writing_257_one_byte_entries_caps_retained_at_256_and_lags_subscriber() {
    let mut runtime = log_runtime();
    let mut cursor = runtime.subscribe_logs().expect("subscribe");

    for expected_seq in 1..=257 {
        let seq = runtime
            .append_log(b"a", CancelFlag::proceed())
            .expect("append one-byte entry");
        assert_eq!(seq, expected_seq);
    }

    assert_eq!(runtime.log_retained_count(), 256);
    assert!(runtime.log_retained_count() <= 256);
    assert_eq!(
        runtime
            .read_log(&mut cursor)
            .expect("read lag notification"),
        Some(LogEvent::Lagged {
            missed: 1,
            next_seq: 2,
        })
    );

    for expected_seq in 2..=257 {
        assert_eq!(
            runtime.read_log(&mut cursor).expect("read retained entry"),
            Some(LogEvent::Entry(LogEntry {
                seq: expected_seq,
                bytes: b"a".to_vec(),
            }))
        );
    }
    assert_eq!(runtime.read_log(&mut cursor).expect("read ring end"), None);
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
}

#[test]
fn entry_over_16384_bytes_returns_mw_rt_011() {
    let mut runtime = log_runtime();
    runtime
        .append_log(&[0_u8; 16_384], CancelFlag::proceed())
        .expect("16384-byte entry");
    assert_eq!(runtime.log_retained_count(), 1);

    let error = runtime
        .append_log(&[0_u8; 16_385], CancelFlag::proceed())
        .expect_err("16385-byte entry");
    assert!(matches!(error, LogError::EntryTooLarge));
    assert_log_code(&error, "MW-RT-011");
    assert_eq!(runtime.log_retained_count(), 1);
}

#[test]
fn capability_off_returns_mw_rt_001() {
    let mut runtime = FakeRuntime::new(RuntimeCaps::none());

    let error = runtime
        .append_log(b"x", CancelFlag::proceed())
        .expect_err("undeclared logs capability");
    assert!(matches!(error, LogError::CapabilityUndeclared));
    assert_log_code(&error, "MW-RT-001");

    let error = runtime
        .append_log(&[0_u8; 16_385], CancelFlag::proceed())
        .expect_err("capability check precedes entry length");
    assert!(matches!(error, LogError::CapabilityUndeclared));
    assert_log_code(&error, "MW-RT-001");
    assert_eq!(runtime.log_retained_count(), 0);
}

#[test]
fn cancel_before_commit_returns_mw_rt_004() {
    let mut runtime = log_runtime();
    runtime
        .append_log(b"x", CancelFlag::proceed())
        .expect("initial valid entry");
    assert_eq!(runtime.log_retained_count(), 1);

    let error = runtime
        .append_log(b"y", CancelFlag::cancelled())
        .expect_err("cancel valid entry");
    assert!(matches!(error, LogError::Cancelled));
    assert_log_code(&error, "MW-RT-004");

    let error = runtime
        .append_log(&[0_u8; 16_385], CancelFlag::cancelled())
        .expect_err("cancellation precedes entry length");
    assert!(matches!(error, LogError::Cancelled));
    assert_log_code(&error, "MW-RT-004");
    assert_eq!(runtime.log_retained_count(), 1);
}
