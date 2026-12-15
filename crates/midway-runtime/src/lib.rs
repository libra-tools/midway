//! In-memory runtime contract. This crate does not touch a host container engine.

mod contract;
mod fake;
mod lifecycle;

pub use contract::{
    CapabilityRequest, RuntimeCapability, RuntimeCaps, RuntimeError, RuntimeStatus,
};
pub use fake::FakeRuntime;
pub use lifecycle::{CancelFlag, ContainerId, ContainerRecord, ContainerState, LifecycleError};
