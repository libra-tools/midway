//! In-memory health status. This module does not run probe commands.

use midway_core::{ErrorCode, MidwayError};

use crate::lifecycle::CancelFlag;

/// Health status, stored as the caller supplied it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    /// The container has not reported a health result yet.
    Starting,
    /// The caller reported the container as healthy.
    Healthy,
    /// The caller reported the container as unhealthy.
    Unhealthy,
}

/// Failure from a health call. A failed update leaves the stored status unchanged.
#[derive(Debug, thiserror::Error)]
pub enum HealthError {
    /// The health capability bit is unset.
    #[error("Requested runtime capability is not declared")]
    CapabilityUndeclared,
    /// The caller cancelled before the status was stored.
    #[error("Cancelled before commit")]
    Cancelled,
}

impl HealthError {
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
        }
    }
}

/// Decides whether a health status may commit.
///
/// An error means the caller must leave the stored status unchanged.
pub(crate) fn commit_health(
    status: HealthStatus,
    cancel: CancelFlag,
    health_declared: bool,
) -> Result<HealthStatus, HealthError> {
    if !health_declared {
        return Err(HealthError::CapabilityUndeclared);
    }
    if cancel.is_cancelled() {
        return Err(HealthError::Cancelled);
    }
    Ok(status)
}
