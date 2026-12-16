//! In-memory project network name judgment. This module never creates a host bridge.

use midway_core::{ErrorCode, MidwayError};

use crate::lifecycle::CancelFlag;

/// One reserved network name. The record does not name a host network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkRecord {
    /// Project that owns the name. Duplicates are judged within one project.
    pub project: String,
    /// Reserved name, stored as the caller supplied it. It is never blank.
    pub name: String,
}

/// Failure from a network reserve call that stored no record.
#[derive(Debug, thiserror::Error)]
pub enum NetworkError {
    /// The network capability bit is unset.
    #[error("Requested runtime capability is not declared")]
    CapabilityUndeclared,
    /// The caller cancelled before the record was stored.
    #[error("Cancelled before commit")]
    Cancelled,
    /// The name is blank, or the same project already reserved it.
    #[error("Network name is empty or already reserved in this project")]
    InvalidOrConflict,
}

impl NetworkError {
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
            Self::InvalidOrConflict => MidwayError::new(
                ErrorCode::InvalidOrDuplicateNetwork,
                "Network name is empty or already reserved in this project",
            ),
        }
    }
}

/// Decides whether `project` may reserve the network `name`.
///
/// Capability is checked first, then cancellation, then a blank name, then a
/// duplicate in `existing`. An error means the caller must not store a record.
pub(crate) fn commit_network(
    existing: &[NetworkRecord],
    project: &str,
    name: &str,
    cancel: CancelFlag,
    network_declared: bool,
) -> Result<NetworkRecord, NetworkError> {
    if !network_declared {
        return Err(NetworkError::CapabilityUndeclared);
    }
    if cancel.is_cancelled() {
        return Err(NetworkError::Cancelled);
    }
    if name.trim().is_empty() {
        return Err(NetworkError::InvalidOrConflict);
    }
    if existing
        .iter()
        .any(|record| record.project == project && record.name == name)
    {
        return Err(NetworkError::InvalidOrConflict);
    }
    Ok(NetworkRecord {
        project: project.to_string(),
        name: name.to_string(),
    })
}
