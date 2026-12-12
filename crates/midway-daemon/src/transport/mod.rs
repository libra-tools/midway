//! Platform-neutral local transport errors and native backends.

use std::io;

use midway_core::{ErrorCode, MidwayError};

#[cfg(unix)]
pub mod unix;

/// Errors produced while creating or authenticating local IPC transports.
#[derive(Debug, thiserror::Error)]
pub enum TransportError {
    /// The endpoint is outside its isolation boundary or cannot be represented safely.
    #[error("unsafe local transport path: {reason}")]
    UnsafePath {
        /// Stable internal reason; public errors intentionally omit it.
        reason: &'static str,
    },

    /// Native identity verification failed or an endpoint already has an owner.
    #[error("local peer denied or endpoint conflict: {reason}")]
    PeerDenied {
        /// Stable internal reason; public errors intentionally omit it.
        reason: &'static str,
        /// Native credential lookup failure, when one occurred.
        #[source]
        source: Option<io::Error>,
    },

    /// A client could not reach the configured daemon endpoint.
    #[error("daemon endpoint is unavailable")]
    Unreachable {
        /// Underlying connection failure.
        #[source]
        source: io::Error,
    },

    /// An unexpected local transport or filesystem operation failed.
    #[error("local transport operation failed")]
    Io {
        /// Underlying server-side or stream failure.
        #[source]
        source: io::Error,
    },
}

impl TransportError {
    #[cfg(unix)]
    pub(crate) fn unsafe_path(reason: &'static str) -> Self {
        Self::UnsafePath { reason }
    }

    #[cfg(unix)]
    pub(crate) fn peer_denied(reason: &'static str) -> Self {
        Self::PeerDenied {
            reason,
            source: None,
        }
    }

    #[cfg(unix)]
    pub(crate) fn peer_denied_io(reason: &'static str, source: io::Error) -> Self {
        Self::PeerDenied {
            reason,
            source: Some(source),
        }
    }

    #[cfg(unix)]
    pub(crate) fn unreachable(source: io::Error) -> Self {
        Self::Unreachable { source }
    }

    #[cfg(unix)]
    pub(crate) fn io(source: io::Error) -> Self {
        Self::Io { source }
    }
}

impl From<TransportError> for MidwayError {
    fn from(error: TransportError) -> Self {
        let (code, message) = match error {
            TransportError::UnsafePath { .. } => {
                (ErrorCode::UnsafeConfigPath, "Unsafe local IPC socket path")
            }
            TransportError::PeerDenied { .. } => (
                ErrorCode::PeerDeniedOrConflict,
                "IPC peer authentication failed or the endpoint is already in use",
            ),
            TransportError::Unreachable { .. } => {
                (ErrorCode::DaemonUnreachable, "Midway daemon is unreachable")
            }
            TransportError::Io { .. } => {
                (ErrorCode::Internal, "Local IPC transport operation failed")
            }
        };
        Self::new(code, message)
    }
}
