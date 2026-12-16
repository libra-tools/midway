//! Capability bits, requests, and the unsupported-capability error.

use midway_core::{ErrorCode, MidwayError};
use serde::Serialize;

/// One operation the caller can ask a runtime to perform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum RuntimeCapability {
    /// Create and inspect in-memory container records.
    Containers,
    /// Commit an in-memory exec outcome.
    Exec,
    /// Commit an in-memory PTY size.
    Pty,
    /// Commit an in-memory mount record inside an allowed root.
    Mount,
    /// Commit an in-memory host port binding record.
    Port,
    /// Reserve an in-memory project network name.
    Network,
    /// Append and read bounded in-memory container log entries.
    Logs,
    /// Record and read the latest in-memory resource sample.
    Stats,
    /// Set and read in-memory health status without running probe commands.
    Health,
}

/// The capabilities a runtime declares.
///
/// An operation whose bit is unset fails before any record is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RuntimeCaps {
    containers: bool,
    exec: bool,
    pty: bool,
    mount: bool,
    port: bool,
    network: bool,
    logs: bool,
    stats: bool,
    health: bool,
}

impl RuntimeCaps {
    /// No capability is declared.
    pub const fn none() -> Self {
        Self {
            containers: false,
            exec: false,
            pty: false,
            mount: false,
            port: false,
            network: false,
            logs: false,
            stats: false,
            health: false,
        }
    }

    /// Returns this set with `capability` declared.
    pub const fn with(self, capability: RuntimeCapability) -> Self {
        match capability {
            RuntimeCapability::Containers => Self {
                containers: true,
                exec: self.exec,
                pty: self.pty,
                mount: self.mount,
                port: self.port,
                network: self.network,
                logs: self.logs,
                stats: self.stats,
                health: self.health,
            },
            RuntimeCapability::Exec => Self {
                containers: self.containers,
                exec: true,
                pty: self.pty,
                mount: self.mount,
                port: self.port,
                network: self.network,
                logs: self.logs,
                stats: self.stats,
                health: self.health,
            },
            RuntimeCapability::Pty => Self {
                containers: self.containers,
                exec: self.exec,
                pty: true,
                mount: self.mount,
                port: self.port,
                network: self.network,
                logs: self.logs,
                stats: self.stats,
                health: self.health,
            },
            RuntimeCapability::Mount => Self {
                containers: self.containers,
                exec: self.exec,
                pty: self.pty,
                mount: true,
                port: self.port,
                network: self.network,
                logs: self.logs,
                stats: self.stats,
                health: self.health,
            },
            RuntimeCapability::Port => Self {
                containers: self.containers,
                exec: self.exec,
                pty: self.pty,
                mount: self.mount,
                port: true,
                network: self.network,
                logs: self.logs,
                stats: self.stats,
                health: self.health,
            },
            RuntimeCapability::Network => Self {
                containers: self.containers,
                exec: self.exec,
                pty: self.pty,
                mount: self.mount,
                port: self.port,
                network: true,
                logs: self.logs,
                stats: self.stats,
                health: self.health,
            },
            RuntimeCapability::Logs => Self {
                containers: self.containers,
                exec: self.exec,
                pty: self.pty,
                mount: self.mount,
                port: self.port,
                network: self.network,
                logs: true,
                stats: self.stats,
                health: self.health,
            },
            RuntimeCapability::Stats => Self {
                containers: self.containers,
                exec: self.exec,
                pty: self.pty,
                mount: self.mount,
                port: self.port,
                network: self.network,
                logs: self.logs,
                stats: true,
                health: self.health,
            },
            RuntimeCapability::Health => Self {
                containers: self.containers,
                exec: self.exec,
                pty: self.pty,
                mount: self.mount,
                port: self.port,
                network: self.network,
                logs: self.logs,
                stats: self.stats,
                health: true,
            },
        }
    }

    /// Reports whether `capability` is declared.
    pub const fn contains(self, capability: RuntimeCapability) -> bool {
        match capability {
            RuntimeCapability::Containers => self.containers,
            RuntimeCapability::Exec => self.exec,
            RuntimeCapability::Pty => self.pty,
            RuntimeCapability::Mount => self.mount,
            RuntimeCapability::Port => self.port,
            RuntimeCapability::Network => self.network,
            RuntimeCapability::Logs => self.logs,
            RuntimeCapability::Stats => self.stats,
            RuntimeCapability::Health => self.health,
        }
    }
}

/// A request that names one capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CapabilityRequest {
    /// The capability the caller wants to use.
    pub capability: RuntimeCapability,
}

/// Counts that a runtime may expose without naming host objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RuntimeStatus {
    /// In-memory records currently stored.
    pub resources: u64,
    /// Probe processes this runtime has started. The fake runtime keeps this at 0.
    pub probes_started: u64,
}

/// Failure from a runtime operation.
#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    /// The requested capability bit is unset.
    #[error("Requested runtime capability is not declared")]
    CapabilityUndeclared,
}

impl RuntimeError {
    /// Maps this error onto the catalog code owned by `midway-core`.
    pub fn midway_error(&self) -> MidwayError {
        match self {
            Self::CapabilityUndeclared => MidwayError::new(
                ErrorCode::CapabilityUndeclared,
                "Requested runtime capability is not declared",
            ),
        }
    }
}
