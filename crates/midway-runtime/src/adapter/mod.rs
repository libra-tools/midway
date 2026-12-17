use std::path::Path;

use crate::contract::{CapabilityRequest, RuntimeError, RuntimeStatus};
use crate::events::RuntimeEventSink;
use crate::exec::{ExecError, ExecOutcome};
use crate::lifecycle::{CancelFlag, ContainerId, ContainerRecord, LifecycleError};
use crate::mount::{MountError, MountRecord};
use crate::network::{NetworkError, NetworkRecord};
use crate::port::{PortBinding, PortError};
use crate::pty::{PtyError, PtySize};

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

    /// Commits one bounded exec without storing stdout bytes.
    fn exec(&mut self, stdout: &[u8], cancel: CancelFlag) -> Result<ExecOutcome, ExecError>;

    /// Creates a container record and emits `ContainerCreated` after storing it.
    fn create_with_sink(
        &mut self,
        name: &str,
        cancel: CancelFlag,
        sink: &mut dyn RuntimeEventSink,
    ) -> Result<ContainerId, LifecycleError>;

    /// Starts a container record and emits `ContainerStarted` after transition.
    fn start_with_sink(
        &mut self,
        id: ContainerId,
        sink: &mut dyn RuntimeEventSink,
    ) -> Result<(), LifecycleError>;

    /// Stops a container record and emits `ContainerStopped` after transition.
    fn stop_with_sink(
        &mut self,
        id: ContainerId,
        sink: &mut dyn RuntimeEventSink,
    ) -> Result<(), LifecycleError>;

    /// Deletes a container record and emits `ContainerDeleted` after removal.
    fn delete_with_sink(
        &mut self,
        id: ContainerId,
        sink: &mut dyn RuntimeEventSink,
    ) -> Result<(), LifecycleError>;

    /// Stores an in-memory PTY session size.
    fn attach(&mut self, cols: u16, rows: u16, cancel: CancelFlag) -> Result<PtySize, PtyError>;

    /// Resizes an existing in-memory PTY session.
    fn resize(&mut self, cols: u16, rows: u16, cancel: CancelFlag) -> Result<PtySize, PtyError>;

    /// Returns the stored in-memory PTY session size.
    fn pty_size(&self) -> Result<PtySize, PtyError>;

    /// Closes the stored in-memory PTY session.
    fn close(&mut self, cancel: CancelFlag) -> Result<(), PtyError>;

    /// Records a path that resolves strictly inside `allowed_root` without mounting.
    fn mount(
        &mut self,
        allowed_root: &Path,
        requested: &Path,
        cancel: CancelFlag,
    ) -> Result<MountRecord, MountError>;

    /// Records one nonzero host port binding within `project`.
    fn bind_port(
        &mut self,
        project: &str,
        host_port: u16,
        cancel: CancelFlag,
    ) -> Result<PortBinding, PortError>;

    /// Reserves one nonempty network name within `project`.
    fn reserve_network(
        &mut self,
        project: &str,
        name: &str,
        cancel: CancelFlag,
    ) -> Result<NetworkRecord, NetworkError>;
}
