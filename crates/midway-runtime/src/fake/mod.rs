//! In-memory runtime. It does not open sockets, mount filesystems, spawn processes, or open a terminal.

use std::collections::BTreeMap;

use crate::contract::{
    CapabilityRequest, RuntimeCapability, RuntimeCaps, RuntimeError, RuntimeStatus,
};
use crate::events::{RuntimeEventName, RuntimeEventSink};
use crate::exec::{ExecError, ExecOutcome, ExecRecord, commit_stdout};
use crate::health::{HealthError, HealthStatus, commit_health};
use crate::lifecycle::{CancelFlag, ContainerId, ContainerRecord, ContainerState, LifecycleError};
use crate::logs::{LogCursor, LogError, LogEvent, LogRing};
use crate::mount::{MountError, MountRecord, commit_mount};
use crate::network::{NetworkError, NetworkRecord, commit_network};
use crate::port::{PortBinding, PortError, commit_port};
use crate::pty::{PtyError, PtySession, PtySize, commit_close, commit_size};
use crate::stats::{ResourceSample, StatsError, commit_sample};

/// Fake runtime whose records live only in this process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeRuntime {
    caps: RuntimeCaps,
    resources: u64,
    probes_started: u64,
    exec_records: Vec<ExecRecord>,
    log_ring: LogRing,
    mount_records: Vec<MountRecord>,
    mount_syscalls: u64,
    network_records: Vec<NetworkRecord>,
    port_bindings: Vec<PortBinding>,
    pty_session: Option<PtySession>,
    latest_stats: Option<ResourceSample>,
    health_status: Option<HealthStatus>,
    records: BTreeMap<ContainerId, ContainerRecord>,
    next_id: u64,
}

impl FakeRuntime {
    /// Stores no records and starts no probes.
    pub const fn new(caps: RuntimeCaps) -> Self {
        Self {
            caps,
            resources: 0,
            probes_started: 0,
            exec_records: Vec::new(),
            log_ring: LogRing::new(),
            mount_records: Vec::new(),
            mount_syscalls: 0,
            network_records: Vec::new(),
            port_bindings: Vec::new(),
            pty_session: None,
            latest_stats: None,
            health_status: None,
            records: BTreeMap::new(),
            next_id: 1,
        }
    }

    /// Current counts. `resources` is the number of stored container records.
    /// `probes_started` stays 0 because this runtime does not start probes.
    pub const fn status(&self) -> RuntimeStatus {
        RuntimeStatus {
            resources: self.resources,
            probes_started: self.probes_started,
        }
    }

    /// Accepts `request` only when its capability is declared.
    ///
    /// A missing capability returns [`RuntimeError::CapabilityUndeclared`] and
    /// leaves the resource count unchanged.
    pub const fn query(&self, request: CapabilityRequest) -> Result<(), RuntimeError> {
        if self.caps.contains(request.capability) {
            Ok(())
        } else {
            Err(RuntimeError::CapabilityUndeclared)
        }
    }

    /// Stores one `Created` record when `name` is new and `cancel` is clear.
    pub fn create(
        &mut self,
        name: &str,
        cancel: CancelFlag,
    ) -> Result<ContainerId, LifecycleError> {
        self.require_containers()?;
        if cancel.is_cancelled() {
            return Err(LifecycleError::Cancelled);
        }
        if self.records.values().any(|record| record.name == name) {
            return Err(LifecycleError::NameConflict);
        }
        let id = ContainerId::from_raw(self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        self.records.insert(
            id,
            ContainerRecord {
                id,
                name: name.to_string(),
                state: ContainerState::Created,
            },
        );
        self.resources = self.records.len() as u64;
        Ok(id)
    }

    /// Moves a stored record to `Running`.
    pub fn start(&mut self, id: ContainerId) -> Result<(), LifecycleError> {
        self.set_state(id, ContainerState::Running)
    }

    /// Moves a stored record to `Stopped`.
    pub fn stop(&mut self, id: ContainerId) -> Result<(), LifecycleError> {
        self.set_state(id, ContainerState::Stopped)
    }

    /// Removes a stored record.
    pub fn delete(&mut self, id: ContainerId) -> Result<(), LifecycleError> {
        self.require_containers()?;
        if self.records.remove(&id).is_none() {
            return Err(LifecycleError::NotFound);
        }
        self.resources = self.records.len() as u64;
        Ok(())
    }

    /// Emits a creation event only after the record is stored.
    pub fn create_with_sink(
        &mut self,
        name: &str,
        cancel: CancelFlag,
        sink: &mut dyn RuntimeEventSink,
    ) -> Result<ContainerId, LifecycleError> {
        let id = self.create(name, cancel)?;
        sink.emit(RuntimeEventName::ContainerCreated);
        Ok(id)
    }

    /// Emits a start event after the record moves to `Running`.
    pub fn start_with_sink(
        &mut self,
        id: ContainerId,
        sink: &mut dyn RuntimeEventSink,
    ) -> Result<(), LifecycleError> {
        self.start(id)?;
        sink.emit(RuntimeEventName::ContainerStarted);
        Ok(())
    }

    /// Emits a stop event after the record moves to `Stopped`.
    pub fn stop_with_sink(
        &mut self,
        id: ContainerId,
        sink: &mut dyn RuntimeEventSink,
    ) -> Result<(), LifecycleError> {
        self.stop(id)?;
        sink.emit(RuntimeEventName::ContainerStopped);
        Ok(())
    }

    /// Emits a deletion event after the record is removed.
    pub fn delete_with_sink(
        &mut self,
        id: ContainerId,
        sink: &mut dyn RuntimeEventSink,
    ) -> Result<(), LifecycleError> {
        self.delete(id)?;
        sink.emit(RuntimeEventName::ContainerDeleted);
        Ok(())
    }

    /// Returns the stored record for `id`.
    pub fn inspect(&self, id: ContainerId) -> Result<ContainerRecord, LifecycleError> {
        self.require_containers()?;
        self.records
            .get(&id)
            .cloned()
            .ok_or(LifecycleError::NotFound)
    }

    /// Returns stored records in id order.
    pub fn list(&self) -> Result<Vec<ContainerRecord>, LifecycleError> {
        self.require_containers()?;
        Ok(self.records.values().cloned().collect())
    }

    /// Commits one exec when the capability is set, the call is not cancelled,
    /// and `stdout` is within the byte limit. The bytes themselves are not stored.
    pub fn exec(&mut self, stdout: &[u8], cancel: CancelFlag) -> Result<ExecOutcome, ExecError> {
        let outcome = commit_stdout(
            stdout.len(),
            cancel,
            self.caps.contains(RuntimeCapability::Exec),
        )?;
        self.exec_records.push(ExecRecord {
            exit_code: outcome.exit_code,
        });
        Ok(outcome)
    }

    /// Number of exec records that committed.
    pub fn exec_success_count(&self) -> usize {
        self.exec_records.len()
    }

    /// Returns a cursor starting at sequence zero when logs are declared.
    pub fn subscribe_logs(&self) -> Result<LogCursor, LogError> {
        if !self.caps.contains(RuntimeCapability::Logs) {
            return Err(LogError::CapabilityUndeclared);
        }
        Ok(LogCursor::new())
    }

    /// Appends one log entry when the capability, cancellation, and size checks pass.
    pub fn append_log(&mut self, bytes: &[u8], cancel: CancelFlag) -> Result<u64, LogError> {
        self.log_ring
            .append(bytes, cancel, self.caps.contains(RuntimeCapability::Logs))
    }

    /// Reads the next log event for `cursor` when logs are declared.
    pub fn read_log(&self, cursor: &mut LogCursor) -> Result<Option<LogEvent>, LogError> {
        self.log_ring
            .read_next(cursor, self.caps.contains(RuntimeCapability::Logs))
    }

    /// Number of log entries currently retained.
    pub fn log_retained_count(&self) -> usize {
        self.log_ring.retained_len()
    }

    /// Stores one mount record when the capability is set, the call is not cancelled,
    /// and `requested` is strictly inside `allowed_root`.
    pub fn mount(
        &mut self,
        allowed_root: &std::path::Path,
        requested: &std::path::Path,
        cancel: CancelFlag,
    ) -> Result<MountRecord, MountError> {
        let record = commit_mount(
            allowed_root,
            requested,
            cancel,
            self.caps.contains(RuntimeCapability::Mount),
        )?;
        self.mount_records.push(record.clone());
        Ok(record)
    }

    /// Number of mount records that committed.
    pub fn mount_count(&self) -> usize {
        self.mount_records.len()
    }

    /// Number of operating-system mount calls. This runtime never mounts.
    pub const fn mount_syscalls(&self) -> u64 {
        self.mount_syscalls
    }

    /// Stores one network record when the capability is set, the call is not
    /// cancelled, the name is nonempty, and the project has no conflicting name.
    pub fn reserve_network(
        &mut self,
        project: &str,
        name: &str,
        cancel: CancelFlag,
    ) -> Result<NetworkRecord, NetworkError> {
        let record = commit_network(
            &self.network_records,
            project,
            name,
            cancel,
            self.caps.contains(RuntimeCapability::Network),
        )?;
        self.network_records.push(record.clone());
        Ok(record)
    }

    /// Number of network records that committed.
    pub fn network_count(&self) -> usize {
        self.network_records.len()
    }

    /// Stores one host port binding when the capability is set, the call is not
    /// cancelled, the port is nonzero, and the project has no conflicting binding.
    pub fn bind_port(
        &mut self,
        project: &str,
        host_port: u16,
        cancel: CancelFlag,
    ) -> Result<PortBinding, PortError> {
        let binding = commit_port(
            &self.port_bindings,
            project,
            host_port,
            cancel,
            self.caps.contains(RuntimeCapability::Port),
        )?;
        self.port_bindings.push(binding.clone());
        Ok(binding)
    }

    /// Number of host port bindings that committed.
    pub fn port_binding_count(&self) -> usize {
        self.port_bindings.len()
    }

    /// Stores one session when the capability is set, the call is not cancelled,
    /// and both dimensions are in `1..=512`.
    pub fn attach(
        &mut self,
        cols: u16,
        rows: u16,
        cancel: CancelFlag,
    ) -> Result<PtySize, PtyError> {
        let size = commit_size(
            cols,
            rows,
            cancel,
            self.caps.contains(RuntimeCapability::Pty),
        )?;
        self.pty_session = Some(PtySession {
            cols: size.cols,
            rows: size.rows,
        });
        Ok(size)
    }

    /// Replaces the stored session after the same checks as [`Self::attach`].
    ///
    /// A valid size with no stored session returns [`PtyError::Invalid`] and
    /// does not create one.
    pub fn resize(
        &mut self,
        cols: u16,
        rows: u16,
        cancel: CancelFlag,
    ) -> Result<PtySize, PtyError> {
        let size = commit_size(
            cols,
            rows,
            cancel,
            self.caps.contains(RuntimeCapability::Pty),
        )?;
        if self.pty_session.is_none() {
            return Err(PtyError::Invalid);
        }
        self.pty_session = Some(PtySession {
            cols: size.cols,
            rows: size.rows,
        });
        Ok(size)
    }

    /// Returns the stored session size.
    pub fn pty_size(&self) -> Result<PtySize, PtyError> {
        if !self.caps.contains(RuntimeCapability::Pty) {
            return Err(PtyError::CapabilityUndeclared);
        }
        self.pty_session
            .map(|session| PtySize {
                cols: session.cols,
                rows: session.rows,
            })
            .ok_or(PtyError::Invalid)
    }

    /// Removes the stored session when the capability is set and the call is not cancelled.
    pub fn close(&mut self, cancel: CancelFlag) -> Result<(), PtyError> {
        commit_close(
            cancel,
            self.caps.contains(RuntimeCapability::Pty),
            self.pty_session.is_some(),
        )?;
        self.pty_session = None;
        Ok(())
    }

    /// Number of stored PTY sessions. This runtime keeps at most one.
    pub fn pty_session_count(&self) -> usize {
        usize::from(self.pty_session.is_some())
    }

    /// Replaces the latest resource sample when stats are declared.
    pub fn record_stats(
        &mut self,
        cpu_nanos: u64,
        memory_bytes: u64,
    ) -> Result<ResourceSample, StatsError> {
        let sample = commit_sample(
            cpu_nanos,
            memory_bytes,
            self.caps.contains(RuntimeCapability::Stats),
        )?;
        self.latest_stats = Some(sample);
        Ok(sample)
    }

    /// Returns the latest resource sample when stats are declared.
    pub fn latest_stats(&self) -> Result<Option<ResourceSample>, StatsError> {
        if !self.caps.contains(RuntimeCapability::Stats) {
            return Err(StatsError::CapabilityUndeclared);
        }
        Ok(self.latest_stats)
    }

    /// Number of resource samples currently retained.
    pub fn stats_count(&self) -> usize {
        usize::from(self.latest_stats.is_some())
    }

    /// Stores one health status when the capability is set and the call is not cancelled.
    pub fn set_health(
        &mut self,
        status: HealthStatus,
        cancel: CancelFlag,
    ) -> Result<HealthStatus, HealthError> {
        let committed = commit_health(
            status,
            cancel,
            self.caps.contains(RuntimeCapability::Health),
        )?;
        self.health_status = Some(committed);
        Ok(committed)
    }

    /// Returns the stored health status when health is declared.
    pub fn health(&self) -> Result<Option<HealthStatus>, HealthError> {
        if !self.caps.contains(RuntimeCapability::Health) {
            return Err(HealthError::CapabilityUndeclared);
        }
        Ok(self.health_status)
    }

    /// Returns the stored health status without checking capabilities.
    pub const fn stored_health(&self) -> Option<HealthStatus> {
        self.health_status
    }

    fn require_containers(&self) -> Result<(), LifecycleError> {
        if self.caps.contains(RuntimeCapability::Containers) {
            Ok(())
        } else {
            Err(LifecycleError::CapabilityUndeclared)
        }
    }

    fn set_state(&mut self, id: ContainerId, state: ContainerState) -> Result<(), LifecycleError> {
        self.require_containers()?;
        let record = self.records.get_mut(&id).ok_or(LifecycleError::NotFound)?;
        record.state = state;
        Ok(())
    }
}

impl crate::adapter::RuntimeAdapter for FakeRuntime {
    fn status(&self) -> RuntimeStatus {
        Self::status(self)
    }

    fn query(&self, request: CapabilityRequest) -> Result<(), RuntimeError> {
        Self::query(self, request)
    }

    fn create(&mut self, name: &str, cancel: CancelFlag) -> Result<ContainerId, LifecycleError> {
        Self::create(self, name, cancel)
    }

    fn start(&mut self, id: ContainerId) -> Result<(), LifecycleError> {
        Self::start(self, id)
    }

    fn stop(&mut self, id: ContainerId) -> Result<(), LifecycleError> {
        Self::stop(self, id)
    }

    fn delete(&mut self, id: ContainerId) -> Result<(), LifecycleError> {
        Self::delete(self, id)
    }

    fn inspect(&self, id: ContainerId) -> Result<ContainerRecord, LifecycleError> {
        Self::inspect(self, id)
    }

    fn list(&self) -> Result<Vec<ContainerRecord>, LifecycleError> {
        Self::list(self)
    }

    fn exec(&mut self, stdout: &[u8], cancel: CancelFlag) -> Result<ExecOutcome, ExecError> {
        Self::exec(self, stdout, cancel)
    }

    fn create_with_sink(
        &mut self,
        name: &str,
        cancel: CancelFlag,
        sink: &mut dyn RuntimeEventSink,
    ) -> Result<ContainerId, LifecycleError> {
        Self::create_with_sink(self, name, cancel, sink)
    }

    fn start_with_sink(
        &mut self,
        id: ContainerId,
        sink: &mut dyn RuntimeEventSink,
    ) -> Result<(), LifecycleError> {
        Self::start_with_sink(self, id, sink)
    }

    fn stop_with_sink(
        &mut self,
        id: ContainerId,
        sink: &mut dyn RuntimeEventSink,
    ) -> Result<(), LifecycleError> {
        Self::stop_with_sink(self, id, sink)
    }

    fn delete_with_sink(
        &mut self,
        id: ContainerId,
        sink: &mut dyn RuntimeEventSink,
    ) -> Result<(), LifecycleError> {
        Self::delete_with_sink(self, id, sink)
    }

    fn attach(&mut self, cols: u16, rows: u16, cancel: CancelFlag) -> Result<PtySize, PtyError> {
        Self::attach(self, cols, rows, cancel)
    }

    fn resize(&mut self, cols: u16, rows: u16, cancel: CancelFlag) -> Result<PtySize, PtyError> {
        Self::resize(self, cols, rows, cancel)
    }

    fn pty_size(&self) -> Result<PtySize, PtyError> {
        Self::pty_size(self)
    }

    fn close(&mut self, cancel: CancelFlag) -> Result<(), PtyError> {
        Self::close(self, cancel)
    }

    fn mount(
        &mut self,
        allowed_root: &std::path::Path,
        requested: &std::path::Path,
        cancel: CancelFlag,
    ) -> Result<MountRecord, MountError> {
        Self::mount(self, allowed_root, requested, cancel)
    }

    fn bind_port(
        &mut self,
        project: &str,
        host_port: u16,
        cancel: CancelFlag,
    ) -> Result<PortBinding, PortError> {
        Self::bind_port(self, project, host_port, cancel)
    }

    fn reserve_network(
        &mut self,
        project: &str,
        name: &str,
        cancel: CancelFlag,
    ) -> Result<NetworkRecord, NetworkError> {
        Self::reserve_network(self, project, name, cancel)
    }
}
