use crate::contract::{CapabilityRequest, RuntimeError, RuntimeStatus};
use crate::lifecycle::{CancelFlag, ContainerId, ContainerRecord, LifecycleError};

/// Synchronous, object-safe contract for runtime backends.
///
/// Only public `midway-runtime` contract types appear in method signatures; no
/// host runtime handle or transport detail is exposed.
pub trait RuntimeAdapter {
    /// Returns current resource and probe counts.
    fn status(&self) -> RuntimeStatus;

    /// Verifies that the requested capability is enabled.
    fn query(&self, request: CapabilityRequest) -> Result<(), RuntimeError>;

    /// Creates a container record with `ContainerState::Created`.
    fn create(&mut self, name: &str, cancel: CancelFlag) -> Result<ContainerId, LifecycleError>;

    /// Starts an existing created or stopped container.
    fn start(&mut self, id: ContainerId) -> Result<(), LifecycleError>;

    /// Stops a running container.
    fn stop(&mut self, id: ContainerId) -> Result<(), LifecycleError>;

    /// Deletes a container record.
    fn delete(&mut self, id: ContainerId) -> Result<(), LifecycleError>;

    /// Inspects a container record by identifier.
    fn inspect(&self, id: ContainerId) -> Result<ContainerRecord, LifecycleError>;

    /// Lists all currently stored container records.
    fn list(&self) -> Result<Vec<ContainerRecord>, LifecycleError>;
}
