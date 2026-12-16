//! Closed vocabulary of container lifecycle event names. Names carry no container id.

use midway_core::{ErrorCode, MidwayError};

/// Lifecycle event name. No other name may be emitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeEventName {
    /// A container was created.
    ContainerCreated,
    /// A container was started.
    ContainerStarted,
    /// A container was stopped.
    ContainerStopped,
    /// A container was deleted.
    ContainerDeleted,
}

impl RuntimeEventName {
    /// The exact name published for this event.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ContainerCreated => "runtime.container.created",
            Self::ContainerStarted => "runtime.container.started",
            Self::ContainerStopped => "runtime.container.stopped",
            Self::ContainerDeleted => "runtime.container.deleted",
        }
    }

    /// Parses an exact event name. Case and whitespace are significant.
    pub fn parse(name: &str) -> Result<Self, RuntimeEventError> {
        match name {
            "runtime.container.created" => Ok(Self::ContainerCreated),
            "runtime.container.started" => Ok(Self::ContainerStarted),
            "runtime.container.stopped" => Ok(Self::ContainerStopped),
            "runtime.container.deleted" => Ok(Self::ContainerDeleted),
            _ => Err(RuntimeEventError::UnknownEventName),
        }
    }
}

/// Failure from a runtime event call. A failed call emits nothing.
#[derive(Debug, thiserror::Error)]
pub enum RuntimeEventError {
    /// The name is not one of the [`RuntimeEventName`] strings.
    #[error("Runtime event name is outside the closed vocabulary")]
    UnknownEventName,
}

impl RuntimeEventError {
    /// Maps this error onto the catalog code owned by `midway-core`.
    pub fn midway_error(&self) -> MidwayError {
        match self {
            Self::UnknownEventName => MidwayError::new(
                ErrorCode::UnknownRuntimeEvent,
                "Runtime event name is outside the closed vocabulary",
            ),
        }
    }
}

/// Receives lifecycle event names.
pub trait RuntimeEventSink {
    /// Accepts one event name.
    fn emit(&mut self, name: RuntimeEventName);
}

/// Parses `name` and emits it to `sink`.
///
/// An unknown name returns an error without calling the sink.
pub fn emit_named<S: RuntimeEventSink + ?Sized>(
    sink: &mut S,
    name: &str,
) -> Result<RuntimeEventName, RuntimeEventError> {
    let parsed = RuntimeEventName::parse(name)?;
    sink.emit(parsed);
    Ok(parsed)
}
