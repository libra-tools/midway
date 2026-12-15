//! In-memory PTY session. This module does not open a terminal.

use midway_core::{ErrorCode, MidwayError};

use crate::lifecycle::CancelFlag;

/// Inclusive upper bound for a PTY column or row count.
pub(crate) const PTY_MAX: u16 = 512;

const PTY_INVALID: &str = "PTY size is outside 1..=512 or the session does not exist";

/// Column and row count of a committed session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PtySize {
    /// Columns. Accepted values are `1..=512`.
    pub cols: u16,
    /// Rows. Accepted values are `1..=512`.
    pub rows: u16,
}

/// One committed session. Only the size is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PtySession {
    /// Columns committed with this session.
    pub cols: u16,
    /// Rows committed with this session.
    pub rows: u16,
}

/// Failure from a PTY call that did not change the session.
#[derive(Debug, thiserror::Error)]
pub enum PtyError {
    /// The PTY capability bit is unset.
    #[error("Requested runtime capability is not declared")]
    CapabilityUndeclared,
    /// The size is outside `1..=512`, or no session is stored.
    #[error("PTY size is outside 1..=512 or the session does not exist")]
    Invalid,
    /// The caller cancelled before the session was stored or removed.
    #[error("Cancelled before commit")]
    Cancelled,
}

impl PtyError {
    /// Maps this error onto the catalog code owned by `midway-core`.
    pub fn midway_error(&self) -> MidwayError {
        match self {
            Self::CapabilityUndeclared => MidwayError::new(
                ErrorCode::CapabilityUndeclared,
                "Requested runtime capability is not declared",
            ),
            Self::Invalid => MidwayError::new(ErrorCode::InvalidPty, PTY_INVALID),
            Self::Cancelled => {
                MidwayError::new(ErrorCode::CancelledBeforeCommit, "Cancelled before commit")
            }
        }
    }
}

/// Decides whether `cols` and `rows` may commit.
///
/// Capability is checked first, then cancellation, then the size limit.
/// An error means the caller must not store a session.
pub(crate) fn commit_size(
    cols: u16,
    rows: u16,
    cancel: CancelFlag,
    pty_declared: bool,
) -> Result<PtySize, PtyError> {
    if !pty_declared {
        return Err(PtyError::CapabilityUndeclared);
    }
    if cancel.is_cancelled() {
        return Err(PtyError::Cancelled);
    }
    if cols == 0 || rows == 0 || cols > PTY_MAX || rows > PTY_MAX {
        return Err(PtyError::Invalid);
    }
    Ok(PtySize { cols, rows })
}

/// Decides whether an existing session may be removed.
///
/// Capability is checked first, then cancellation, then presence.
/// An error means the caller must leave the session in place.
pub(crate) fn commit_close(
    cancel: CancelFlag,
    pty_declared: bool,
    session_present: bool,
) -> Result<(), PtyError> {
    if !pty_declared {
        return Err(PtyError::CapabilityUndeclared);
    }
    if cancel.is_cancelled() {
        return Err(PtyError::Cancelled);
    }
    if !session_present {
        return Err(PtyError::Invalid);
    }
    Ok(())
}
