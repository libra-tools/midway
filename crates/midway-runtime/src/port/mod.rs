//! In-memory host port binding judgment. This module never opens a socket.

use midway_core::{ErrorCode, MidwayError};

use crate::lifecycle::CancelFlag;

/// One committed port binding. The record does not hold a host socket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortBinding {
    /// Project that owns the binding. Conflicts are judged within one project.
    pub project: String,
    /// Bound host port. A committed record never holds 0.
    pub host_port: u16,
}

/// Failure from a port bind call that stored no record.
#[derive(Debug, thiserror::Error)]
pub enum PortError {
    /// The port capability bit is unset.
    #[error("Requested runtime capability is not declared")]
    CapabilityUndeclared,
    /// The caller cancelled before the record was stored.
    #[error("Cancelled before commit")]
    Cancelled,
    /// The requested host port is 0.
    #[error("Host port must not be 0")]
    InvalidPort,
    /// The same project already bound this host port.
    #[error("Host port is already bound in this project")]
    Conflict,
}

impl PortError {
    /// Maps this error onto the catalog code owned by `midway-core`.
    pub fn midway_error(&self) -> MidwayError {
        match self {
            Self::CapabilityUndeclared => MidwayError::new(
                ErrorCode::CapabilityUndeclared,
                "Requested runtime capability is not declared",
            ),
            Self::Cancelled => {
                MidwayError::new(ErrorCode::CancelledBeforeCommit, "Cancelled before commit")
            }
            Self::InvalidPort => {
                MidwayError::new(ErrorCode::InvalidHostPort, "Host port must not be 0")
            }
            Self::Conflict => MidwayError::new(
                ErrorCode::HostPortConflict,
                "Host port is already bound in this project",
            ),
        }
    }
}

/// Decides whether `project` may commit a binding for `host_port`.
///
/// Capability is checked first, then cancellation, then port 0, then a conflict
/// with `existing`. An error means the caller must not store a record.
pub(crate) fn commit_port(
    existing: &[PortBinding],
    project: &str,
    host_port: u16,
    cancel: CancelFlag,
    port_declared: bool,
) -> Result<PortBinding, PortError> {
    if !port_declared {
        return Err(PortError::CapabilityUndeclared);
    }
    if cancel.is_cancelled() {
        return Err(PortError::Cancelled);
    }
    if host_port == 0 {
        return Err(PortError::InvalidPort);
    }
    if existing
        .iter()
        .any(|binding| binding.project == project && binding.host_port == host_port)
    {
        return Err(PortError::Conflict);
    }
    Ok(PortBinding {
        project: project.to_string(),
        host_port,
    })
}
