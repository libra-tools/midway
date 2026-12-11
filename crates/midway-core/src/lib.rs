//! Core types, isolation paths, and error boundaries for Midway.

pub mod envelope;
pub mod error;
pub mod paths;
pub mod redaction;
pub mod telemetry;

pub use envelope::{Envelope, EnvelopeError, SCHEMA_VERSION};
pub use error::MidwayError;
pub use error::catalog::{ERROR_CATALOG, ErrorCatalogEntry, ErrorCategory, ErrorCode};
pub use redaction::{REDACTED_MARKER, RedactedString};

pub use paths::{MidwayPaths, PathsError};

/// Core error type for Midway foundation operations.
pub type CoreError = PathsError;

/// Standard result type returned by `midway-core`.
pub type CoreResult<T> = Result<T, CoreError>;
