//! In-memory exec. This module does not spawn a process.

use midway_core::{ErrorCode, MidwayError};

use crate::lifecycle::CancelFlag;

/// Maximum accepted stdout length, in bytes.
pub(crate) const STDOUT_LIMIT: usize = 65_536;

/// Outcome stored after a successful exec.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecOutcome {
    /// Exit code of the fake process. Accepted output commits as 0.
    pub exit_code: u8,
}

/// One committed exec. The stdout bytes are not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ExecRecord {
    /// Exit code committed with this record.
    pub exit_code: u8,
}

/// Failure from an exec that did not commit a record.
#[derive(Debug, thiserror::Error)]
pub enum ExecError {
    /// The exec capability bit is unset.
    #[error("Requested runtime capability is not declared")]
    CapabilityUndeclared,
    /// Stdout is longer than [`STDOUT_LIMIT`].
    #[error("Exec stdout exceeds 65536 bytes")]
    OutputTooLarge,
    /// The caller cancelled before the record was stored.
    #[error("Cancelled before commit")]
    Cancelled,
}

impl ExecError {
    /// Maps this error onto the catalog code owned by `midway-core`.
    pub fn midway_error(&self) -> MidwayError {
        match self {
            Self::CapabilityUndeclared => MidwayError::new(
                ErrorCode::CapabilityUndeclared,
                "Requested runtime capability is not declared",
            ),
            Self::OutputTooLarge => {
                MidwayError::new(ErrorCode::OutputTooLarge, "Exec stdout exceeds 65536 bytes")
            }
            Self::Cancelled => {
                MidwayError::new(ErrorCode::CancelledBeforeCommit, "Cancelled before commit")
            }
        }
    }
}

/// Decides whether `stdout_len` may commit.
///
/// Capability is checked first, then cancellation, then the length limit.
/// An error means the caller must not store a success record.
pub(crate) fn commit_stdout(
    stdout_len: usize,
    cancel: CancelFlag,
    exec_declared: bool,
) -> Result<ExecOutcome, ExecError> {
    if !exec_declared {
        return Err(ExecError::CapabilityUndeclared);
    }
    if cancel.is_cancelled() {
        return Err(ExecError::Cancelled);
    }
    if stdout_len > STDOUT_LIMIT {
        return Err(ExecError::OutputTooLarge);
    }
    Ok(ExecOutcome { exit_code: 0 })
}
