use std::error::Error;

use midway_core::MidwayError;
use midway_runtime::{
    CancelFlag, ContainerId, ContainerState, ExecError, ExecOutcome, FakeRuntime, LifecycleError,
    RuntimeAdapter, RuntimeCapability, RuntimeCaps, RuntimeEventName, RuntimeEventSink,
};

type TestResult = Result<(), Box<dyn Error>>;

#[derive(Debug, Default)]
struct VecSink {
    events: Vec<RuntimeEventName>,
}

impl RuntimeEventSink for VecSink {
    fn emit(&mut self, name: RuntimeEventName) {
        self.events.push(name);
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

/// Requires exactly one event, checked by variant and by published name.
fn assert_single_event(sink: &VecSink, event: RuntimeEventName, name: &str) {
    assert_eq!(sink.events, [event]);
    let names: Vec<&str> = sink.events.iter().map(|event| event.as_str()).collect();
    assert_eq!(names, [name]);
}

/// Compiles only while each method has exactly this signature.
fn pin_exec_event_signatures<R: RuntimeAdapter>() {
    let _: fn(&mut R, &[u8], CancelFlag) -> Result<ExecOutcome, ExecError> = R::exec;
    let _: fn(
        &mut R,
        &str,
        CancelFlag,
        &mut dyn RuntimeEventSink,
    ) -> Result<ContainerId, LifecycleError> = R::create_with_sink;
    let _: fn(&mut R, ContainerId, &mut dyn RuntimeEventSink) -> Result<(), LifecycleError> =
        R::start_with_sink;
    let _: fn(&mut R, ContainerId, &mut dyn RuntimeEventSink) -> Result<(), LifecycleError> =
        R::stop_with_sink;
    let _: fn(&mut R, ContainerId, &mut dyn RuntimeEventSink) -> Result<(), LifecycleError> =
        R::delete_with_sink;
}

// `R: RuntimeAdapter` keeps this call on the trait, not on an inherent method.
fn exec_abcd<R: RuntimeAdapter>(runtime: &mut R) -> Result<ExecOutcome, ExecError> {
    runtime.exec(b"abcd", CancelFlag::proceed())
}

#[test]
fn generic_exec_commits_exit_zero() -> TestResult {
    pin_exec_event_signatures::<FakeRuntime>();

    let mut runtime = runtime_with(RuntimeCapability::Exec);
    assert_eq!(exec_abcd(&mut runtime)?, ExecOutcome { exit_code: 0 });
    assert_eq!(runtime.exec_success_count(), 1);
    Ok(())
}

#[test]
fn dyn_cancelled_exec_returns_code_and_commits_nothing() -> TestResult {
    let mut runtime = runtime_with(RuntimeCapability::Exec);
    let adapter: &mut dyn RuntimeAdapter = &mut runtime;
    let Err(error) = adapter.exec(b"abcd", CancelFlag::cancelled()) else {
        return Err("cancelled exec committed".into());
    };
    assert!(matches!(error, ExecError::Cancelled));
    assert_runtime_code(&error.midway_error(), "MW-RT-004");
    assert_eq!(runtime.exec_success_count(), 0);
    Ok(())
}

#[test]
fn dyn_create_with_sink_emits_created() -> TestResult {
    let mut runtime = runtime_with(RuntimeCapability::Containers);
    let adapter: &mut dyn RuntimeAdapter = &mut runtime;
    let mut sink = VecSink::default();
    let id = adapter.create_with_sink("alpha", CancelFlag::proceed(), &mut sink)?;
    assert_single_event(
        &sink,
        RuntimeEventName::ContainerCreated,
        "runtime.container.created",
    );
    let record = adapter.inspect(id)?;
    assert_eq!(record.name, "alpha");
    assert_eq!(record.state, ContainerState::Created);
    Ok(())
}

#[test]
fn dyn_start_with_sink_emits_started() -> TestResult {
    let mut runtime = runtime_with(RuntimeCapability::Containers);
    let adapter: &mut dyn RuntimeAdapter = &mut runtime;
    let id = adapter.create("alpha", CancelFlag::proceed())?;
    let mut sink = VecSink::default();
    adapter.start_with_sink(id, &mut sink)?;
    assert_single_event(
        &sink,
        RuntimeEventName::ContainerStarted,
        "runtime.container.started",
    );
    assert_eq!(adapter.inspect(id)?.state, ContainerState::Running);
    Ok(())
}

#[test]
fn dyn_stop_with_sink_emits_stopped() -> TestResult {
    let mut runtime = runtime_with(RuntimeCapability::Containers);
    let adapter: &mut dyn RuntimeAdapter = &mut runtime;
    let id = adapter.create("alpha", CancelFlag::proceed())?;
    adapter.start(id)?;
    let mut sink = VecSink::default();
    adapter.stop_with_sink(id, &mut sink)?;
    assert_single_event(
        &sink,
        RuntimeEventName::ContainerStopped,
        "runtime.container.stopped",
    );
    assert_eq!(adapter.inspect(id)?.state, ContainerState::Stopped);
    Ok(())
}

#[test]
fn dyn_delete_with_sink_emits_deleted() -> TestResult {
    let mut runtime = runtime_with(RuntimeCapability::Containers);
    let adapter: &mut dyn RuntimeAdapter = &mut runtime;
    let id = adapter.create("alpha", CancelFlag::proceed())?;
    let mut sink = VecSink::default();
    adapter.delete_with_sink(id, &mut sink)?;
    assert_single_event(
        &sink,
        RuntimeEventName::ContainerDeleted,
        "runtime.container.deleted",
    );
    assert!(adapter.list()?.is_empty());
    Ok(())
}

#[test]
fn dyn_cancelled_create_with_sink_returns_code() -> TestResult {
    let mut runtime = runtime_with(RuntimeCapability::Containers);
    let adapter: &mut dyn RuntimeAdapter = &mut runtime;
    let mut sink = VecSink::default();
    let Err(error) = adapter.create_with_sink("alpha", CancelFlag::cancelled(), &mut sink) else {
        return Err("cancelled create committed".into());
    };
    assert!(matches!(error, LifecycleError::Cancelled));
    assert_runtime_code(&error.midway_error(), "MW-RT-004");
    Ok(())
}

#[test]
fn dyn_cancelled_create_with_sink_emits_nothing() -> TestResult {
    let mut runtime = runtime_with(RuntimeCapability::Containers);
    let adapter: &mut dyn RuntimeAdapter = &mut runtime;
    let mut sink = VecSink::default();
    let result = adapter.create_with_sink("alpha", CancelFlag::cancelled(), &mut sink);
    assert!(result.is_err());
    assert!(sink.events.is_empty());
    assert!(adapter.list()?.is_empty());
    Ok(())
}
