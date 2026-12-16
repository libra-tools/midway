//! In-memory runtime contract. This crate does not touch a host container engine.

mod adapter;
mod contract;
mod events;
mod exec;
mod fake;
mod health;
mod lifecycle;
mod logs;
mod mount;
mod network;
mod port;
mod pty;
mod stats;

pub use adapter::RuntimeAdapter;
pub use contract::{
    CapabilityRequest, RuntimeCapability, RuntimeCaps, RuntimeError, RuntimeStatus,
};
pub use events::{RuntimeEventError, RuntimeEventName, RuntimeEventSink, emit_named};
pub use exec::{ExecError, ExecOutcome};
pub use fake::FakeRuntime;
pub use health::{HealthError, HealthStatus};
pub use lifecycle::{CancelFlag, ContainerId, ContainerRecord, ContainerState, LifecycleError};
pub use logs::{LogCursor, LogEntry, LogError, LogEvent};
pub use mount::{MountError, MountRecord};
pub use network::{NetworkError, NetworkRecord};
pub use port::{PortBinding, PortError};
pub use pty::{PtyError, PtySize};
pub use stats::{ResourceSample, StatsError};
