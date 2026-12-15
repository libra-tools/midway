use midway_runtime::{
    CancelFlag, ContainerState, FakeRuntime, LifecycleError, RuntimeCapability, RuntimeCaps,
};

fn containers() -> FakeRuntime {
    FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Containers))
}

fn assert_runtime_code(error: &LifecycleError, code: &str) {
    let midway_error = error.midway_error();
    let details = midway_error.details();
    assert_eq!(details.code, code);
    assert_eq!(details.exit_code, 30);
    assert!(!details.retryable);
}

#[test]
fn create_start_stop_delete_round_trip() {
    let mut runtime = containers();
    let id = runtime
        .create("app", CancelFlag::proceed())
        .expect("create");
    let listed = runtime.list().expect("list after create");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, id);
    assert_eq!(listed[0].name, "app");
    assert_eq!(listed[0].state, ContainerState::Created);
    assert_eq!(runtime.status().resources, 1);
    assert_eq!(runtime.status().probes_started, 0);

    runtime.start(id).expect("start");
    assert_eq!(
        runtime.inspect(id).expect("inspect running").state,
        ContainerState::Running
    );

    runtime.stop(id).expect("stop");
    assert_eq!(
        runtime.inspect(id).expect("inspect stopped").state,
        ContainerState::Stopped
    );

    runtime.delete(id).expect("delete");
    assert!(runtime.list().expect("list after delete").is_empty());
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
}

#[test]
fn duplicate_name_keeps_one_record() {
    let mut runtime = containers();
    let id = runtime
        .create("app", CancelFlag::proceed())
        .expect("first create");
    let error = runtime
        .create("app", CancelFlag::proceed())
        .expect_err("duplicate name");
    assert!(matches!(error, LifecycleError::NameConflict));
    assert_runtime_code(&error, "MW-RT-002");

    let listed = runtime.list().expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, id);
    assert_eq!(runtime.status().resources, 1);
    assert_eq!(runtime.status().probes_started, 0);
}

#[test]
fn unknown_id_inspect_leaves_resource_count() {
    let mut runtime = containers();
    let kept = runtime.create("kept", CancelFlag::proceed()).expect("kept");
    let gone = runtime.create("gone", CancelFlag::proceed()).expect("gone");
    runtime.delete(gone).expect("delete gone");
    let before = runtime.status().resources;
    let error = runtime.inspect(gone).expect_err("unknown id");
    assert!(matches!(error, LifecycleError::NotFound));
    assert_runtime_code(&error, "MW-RT-003");
    assert_eq!(runtime.status().resources, before);
    assert_eq!(before, 1);
    let listed = runtime.list().expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, kept);
    assert_eq!(runtime.status().probes_started, 0);
}

#[test]
fn cancel_before_commit_stores_nothing() {
    let mut runtime = containers();
    let error = runtime
        .create("app", CancelFlag::cancelled())
        .expect_err("cancelled create");
    assert!(matches!(error, LifecycleError::Cancelled));
    assert_runtime_code(&error, "MW-RT-004");
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
    assert!(runtime.list().expect("list").is_empty());
}

#[test]
fn missing_capability_create_stores_nothing() {
    let mut runtime = FakeRuntime::new(RuntimeCaps::none());
    let error = runtime
        .create("app", CancelFlag::proceed())
        .expect_err("missing capability");
    assert!(matches!(error, LifecycleError::CapabilityUndeclared));
    assert_runtime_code(&error, "MW-RT-001");
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
}
