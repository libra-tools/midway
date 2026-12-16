//! Shared JSON response envelope for CLI and control-plane IPC.

use serde::{Deserialize, Serialize};

use crate::error::MidwayError;
use crate::error::catalog::ErrorCategory;

/// Frozen JSON envelope schema version for Midway CLI and control plane.
pub const SCHEMA_VERSION: &str = "1";

/// Machine-readable JSON response envelope shared across CLI and control plane.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Envelope<T> {
    pub schema_version: &'static str,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<EnvelopeError>,
}

/// Structured error payload serialized inside [`Envelope`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvelopeError {
    pub code: String,
    pub category: String,
    pub message: String,
    pub hint: Option<String>,
    pub retryable: bool,
}

impl<T> Envelope<T> {
    /// Creates a successful JSON envelope containing `data`.
    pub fn ok(data: T) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            ok: true,
            data: Some(data),
            error: None,
        }
    }

    /// Creates a failed JSON envelope from a [`MidwayError`] for any typed payload `T`.
    pub fn err_typed(err: &MidwayError) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            ok: false,
            data: None,
            error: Some(EnvelopeError::from_midway_error(err)),
        }
    }
}

impl Envelope<()> {
    /// Creates a failed JSON envelope from a [`MidwayError`].
    pub fn err(err: &MidwayError) -> Self {
        Self::err_typed(err)
    }
}

impl EnvelopeError {
    /// Converts a [`MidwayError`] into the public JSON envelope error payload.
    pub fn from_midway_error(err: &MidwayError) -> Self {
        let details = err.details();
        Self {
            code: details.code.to_owned(),
            category: category_label(details.category).to_owned(),
            message: details.message.clone(),
            hint: details.hint.clone(),
            retryable: details.retryable,
        }
    }
}

impl From<&MidwayError> for EnvelopeError {
    fn from(err: &MidwayError) -> Self {
        Self::from_midway_error(err)
    }
}

fn category_label(category: ErrorCategory) -> &'static str {
    match category {
        ErrorCategory::Core => "Core",
        ErrorCategory::Config => "Config",
        ErrorCategory::Cli => "Cli",
        ErrorCategory::Ipc => "Ipc",
        ErrorCategory::Runtime => "Runtime",
        ErrorCategory::Bounds => "Bounds",
        ErrorCategory::Ledger => "Ledger",
    }
}
