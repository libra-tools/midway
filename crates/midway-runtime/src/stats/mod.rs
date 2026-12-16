//! Single in-memory resource sample. This module does not read host cgroups or `/proc`.

use midway_core::{ErrorCode, MidwayError};

/// One CPU and memory snapshot, stored as the caller supplied it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceSample {
    /// CPU time in nanoseconds.
    pub cpu_nanos: u64,
    /// Memory in bytes.
    pub memory_bytes: u64,
}

/// Failure from a stats call. A failed record stores no sample.
#[derive(Debug, thiserror::Error)]
pub enum StatsError {
    /// The stats capability bit is unset.
    #[error("Requested runtime capability is not declared")]
    CapabilityUndeclared,
}

impl StatsError {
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

/// Decides whether a sample may commit.
///
/// An error means the caller must leave the stored sample unchanged.
pub(crate) fn commit_sample(
    cpu_nanos: u64,
    memory_bytes: u64,
    stats_declared: bool,
) -> Result<ResourceSample, StatsError> {
    if !stats_declared {
        return Err(StatsError::CapabilityUndeclared);
    }
    Ok(ResourceSample {
        cpu_nanos,
        memory_bytes,
    })
}
