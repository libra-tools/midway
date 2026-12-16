use midway_runtime::{FakeRuntime, ResourceSample, RuntimeCapability, RuntimeCaps, StatsError};

fn assert_stats_code(error: &StatsError) {
    let midway_error = error.midway_error();
    let details = midway_error.details();
    assert_eq!(details.code, "MW-RT-001");
    assert_eq!(details.exit_code, 30);
    assert!(!details.retryable);
}

#[test]
fn consecutive_samples_keep_only_latest_with_count_one() {
    let mut runtime = FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Stats));

    runtime
        .record_stats(100, 1024)
        .expect("record first sample");
    runtime
        .record_stats(250, 4096)
        .expect("record second sample");

    assert_eq!(runtime.stats_count(), 1);
    assert_eq!(
        runtime.latest_stats().expect("read stats"),
        Some(ResourceSample {
            cpu_nanos: 250,
            memory_bytes: 4096,
        })
    );
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
}

#[test]
fn capability_off_returns_mw_rt_001_with_count_zero() {
    let mut runtime = FakeRuntime::new(RuntimeCaps::none());

    let error = runtime
        .record_stats(100, 1024)
        .expect_err("record without stats capability");
    assert!(matches!(error, StatsError::CapabilityUndeclared));
    assert_stats_code(&error);
    assert_eq!(runtime.stats_count(), 0);

    let error = runtime
        .latest_stats()
        .expect_err("read without stats capability");
    assert!(matches!(error, StatsError::CapabilityUndeclared));
    assert_stats_code(&error);
    assert_eq!(runtime.stats_count(), 0);
}
