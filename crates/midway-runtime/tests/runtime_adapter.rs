use std::error::Error;

use midway_core::MidwayError;
use midway_runtime::{
    CancelFlag, CapabilityRequest, ContainerId, ContainerRecord, ContainerState, FakeRuntime,
    LifecycleError, RuntimeAdapter, RuntimeCapability, RuntimeCaps, RuntimeError, RuntimeStatus,
};

type TestResult = Result<(), Box<dyn Error>>;

const EMPTY_STATUS: RuntimeStatus = RuntimeStatus {
    resources: 0,
    probes_started: 0,
};

fn containers() -> FakeRuntime {
    FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Containers))
}

fn assert_runtime_code(error: &MidwayError, code: &str) {
    let details = error.details();
    assert_eq!(details.code, code);
    assert_eq!(details.exit_code, 30);
    assert!(!details.retryable);
}

fn alpha(id: ContainerId, state: ContainerState) -> ContainerRecord {
    ContainerRecord {
        id,
        name: "alpha".to_string(),
        state,
    }
}

// The helpers below only know `R: RuntimeAdapter`, so every call goes through the
// trait and cannot resolve to an inherent `FakeRuntime` method.

/// Compiles only while each method has exactly this signature. Every type named
/// here is public in `midway_runtime` or built in, so no host handle can appear.
fn pin_signatures<R: RuntimeAdapter>() {
    let _: fn(&R) -> RuntimeStatus = R::status;
    let _: fn(&R, CapabilityRequest) -> Result<(), RuntimeError> = R::query;
    let _: fn(&mut R, &str, CancelFlag) -> Result<ContainerId, LifecycleError> = R::create;
    let _: fn(&mut R, ContainerId) -> Result<(), LifecycleError> = R::start;
    let _: fn(&mut R, ContainerId) -> Result<(), LifecycleError> = R::stop;
    let _: fn(&mut R, ContainerId) -> Result<(), LifecycleError> = R::delete;
    let _: fn(&R, ContainerId) -> Result<ContainerRecord, LifecycleError> = R::inspect;
    let _: fn(&R) -> Result<Vec<ContainerRecord>, LifecycleError> = R::list;
}

fn create_alpha<R: RuntimeAdapter>(runtime: &mut R) -> Result<ContainerId, LifecycleError> {
    runtime.create("alpha", CancelFlag::proceed())
}

fn check_create<R: RuntimeAdapter>(runtime: &mut R) -> TestResult {
    let id = create_alpha(runtime)?;
    assert_eq!(runtime.inspect(id)?, alpha(id, ContainerState::Created));
    assert_eq!(runtime.status().resources, 1);
    Ok(())
}

fn check_start<R: RuntimeAdapter>(runtime: &mut R) -> TestResult {
    let id = create_alpha(runtime)?;
    assert_eq!(runtime.inspect(id)?.state, ContainerState::Created);
    runtime.start(id)?;
    assert_eq!(runtime.inspect(id)?, alpha(id, ContainerState::Running));
    Ok(())
}

fn check_stop<R: RuntimeAdapter>(runtime: &mut R) -> TestResult {
    let id = create_alpha(runtime)?;
    runtime.start(id)?;
    assert_eq!(runtime.inspect(id)?.state, ContainerState::Running);
    runtime.stop(id)?;
    assert_eq!(runtime.inspect(id)?, alpha(id, ContainerState::Stopped));
    Ok(())
}

fn check_list<R: RuntimeAdapter>(runtime: &mut R) -> TestResult {
    assert!(runtime.list()?.is_empty());
    let id = create_alpha(runtime)?;
    let listed = runtime.list()?;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed, [alpha(id, ContainerState::Created)]);
    Ok(())
}

fn check_delete<R: RuntimeAdapter>(runtime: &mut R) -> TestResult {
    let id = create_alpha(runtime)?;
    runtime.delete(id)?;
    let Err(error) = runtime.inspect(id) else {
        return Err("inspect returned a deleted container".into());
    };
    assert!(matches!(error, LifecycleError::NotFound));
    assert_runtime_code(&error.midway_error(), "MW-RT-003");
    assert!(runtime.list()?.is_empty());
    assert_eq!(runtime.status(), EMPTY_STATUS);
    Ok(())
}

#[test]
fn dyn_adapter_reports_status() {
    let mut runtime = FakeRuntime::new(RuntimeCaps::none());
    let adapter: &mut dyn RuntimeAdapter = &mut runtime;
    assert_eq!(adapter.status(), EMPTY_STATUS);
}

#[test]
fn signatures_use_only_public_contract_types() {
    pin_signatures::<FakeRuntime>();
}

#[test]
fn generic_create_stores_created_record() -> TestResult {
    check_create(&mut containers())
}

#[test]
fn generic_start_moves_created_to_running() -> TestResult {
    check_start(&mut containers())
}

#[test]
fn generic_stop_moves_running_to_stopped() -> TestResult {
    check_stop(&mut containers())
}

#[test]
fn generic_list_returns_stored_records() -> TestResult {
    check_list(&mut containers())
}

#[test]
fn generic_delete_makes_inspect_return_not_found() -> TestResult {
    check_delete(&mut containers())
}

#[test]
fn dyn_query_rejects_undeclared_capability() -> TestResult {
    let request = CapabilityRequest {
        capability: RuntimeCapability::Containers,
    };

    let mut denied = FakeRuntime::new(RuntimeCaps::none());
    let adapter: &mut dyn RuntimeAdapter = &mut denied;
    let Err(error) = adapter.query(request) else {
        return Err("query accepted an undeclared capability".into());
    };
    assert_runtime_code(&error.midway_error(), "MW-RT-001");
    assert_eq!(adapter.status(), EMPTY_STATUS);

    // The same request passes once declared, so the rejection depends on the caps.
    let mut declared = containers();
    let adapter: &mut dyn RuntimeAdapter = &mut declared;
    adapter.query(request)?;
    Ok(())
}
