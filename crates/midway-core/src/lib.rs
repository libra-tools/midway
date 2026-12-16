//! Core types, isolation paths, and error boundaries for Midway.

pub mod bounds;
pub mod config;
pub mod envelope;
pub mod error;
pub mod ledger;
pub mod paths;
pub mod redaction;
pub mod state;
pub mod telemetry;

pub use bounds::{ArchiveEntryMeta, BoundsError, check_archive_budget};
pub use config::{CONFIG_SCHEMA_VERSION, ConfigError, MidwayConfig};
pub use envelope::{Envelope, EnvelopeError, SCHEMA_VERSION};
pub use error::MidwayError;
pub use error::catalog::{ERROR_CATALOG, ErrorCatalogEntry, ErrorCategory, ErrorCode};
pub use ledger::{
    LEDGER_FILE_NAME, LEDGER_SCHEMA_VERSION, LedgerError, ResourceKind, ResourceLedger,
    ResourcePhase, ResourceRecord, load_ledger, save_ledger,
};
pub use redaction::{REDACTED_MARKER, RedactedString};
pub use state::{MidwayState, STATE_SCHEMA_VERSION, StateError};

pub use paths::{MidwayPaths, PathsError};

/// Core error type for Midway foundation operations.
pub type CoreError = PathsError;

/// Standard result type returned by `midway-core`.
pub type CoreResult<T> = Result<T, CoreError>;
