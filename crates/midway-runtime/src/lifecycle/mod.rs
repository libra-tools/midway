//! In-memory container lifecycle. Records never leave this process.

use midway_core::{ErrorCode, MidwayError};
use serde::Serialize;

/// Whether a mutating call is already cancelled.
///
/// A cancelled flag is checked before any record is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancelFlag {
    cancelled: bool,
}

impl CancelFlag {
    /// The call may commit when every other check passes.
    pub const fn proceed() -> Self {
        Self { cancelled: false }
    }

    /// The call must fail before it stores a record.
    pub const fn cancelled() -> Self {
        Self { cancelled: true }
    }

    /// Reports whether the caller cancelled this call.
    pub const fn is_cancelled(self) -> bool {
        self.cancelled
    }
}

/// Identity of one in-memory container record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct ContainerId(u64);

impl ContainerId {
    pub(crate) const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// Numeric value of this id. It does not name a host object.
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Lifecycle state stored with a container record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ContainerState {
    /// `create` committed and `start` has not run.
    Created,
    /// `start` committed.
    Running,
    /// `stop` committed.
    Stopped,
}

/// One stored container. The id is not a host handle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContainerRecord {
    /// Id assigned when `create` commits.
    pub id: ContainerId,
    /// Caller-supplied name. A second `create` with the same name is rejected.
    pub name: String,
    /// `Created`, `Running`, or `Stopped`.
    pub state: ContainerState,
}

/// Failure from a lifecycle operation.
#[derive(Debug, thiserror::Error)]
pub enum LifecycleError {
    /// The containers capability bit is unset.
    #[error("Requested runtime capability is not declared")]
    CapabilityUndeclared,
    /// A container with this name is already stored.
    #[error("Container name already exists")]
    NameConflict,
    /// No stored record has this id.
    #[error("Container does not exist")]
    NotFound,
    /// The caller cancelled before the record was stored.
    #[error("Cancelled before commit")]
    Cancelled,
}

impl LifecycleError {
    /// Maps this error onto the catalog code owned by `midway-core`.
    pub fn midway_error(&self) -> MidwayError {
        match self {
            Self::CapabilityUndeclared => MidwayError::new(
                ErrorCode::CapabilityUndeclared,
                "Requested runtime capability is not declared",
            ),
            Self::NameConflict => {
                MidwayError::new(ErrorCode::NameConflict, "Container name already exists")
            }
            Self::NotFound => {
                MidwayError::new(ErrorCode::ContainerNotFound, "Container does not exist")
            }
            Self::Cancelled => {
                MidwayError::new(ErrorCode::CancelledBeforeCommit, "Cancelled before commit")
            }
        }
    }
}
