//! Structured errors for callers and CLI output.

pub mod catalog;

use std::fmt;

use self::catalog::{ErrorCategory, ErrorCode};
use crate::{paths::PathsError, redaction::sanitize_secret_text};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ErrorDetails {
    pub code: &'static str,
    pub category: ErrorCategory,
    pub message: String,
    pub hint: Option<String>,
    pub retryable: bool,
    pub exit_code: u8,
}

#[derive(Debug, Serialize)]
#[serde(transparent)]
pub struct MidwayError(ErrorDetails);

impl MidwayError {
    /// Creates an error with a message suitable for public output.
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        let entry = code.entry();
        Self(ErrorDetails {
            code: entry.code,
            category: entry.category,
            message: message.into(),
            hint: None,
            retryable: entry.retryable,
            exit_code: entry.exit_code,
        })
    }

    /// Removes the supplied secrets before storing the message.
    pub fn redacted_message(code: ErrorCode, message: &str, secrets: &[&str]) -> Self {
        Self::new(code, sanitize_secret_text(message, secrets))
    }

    /// Adds a public remediation hint.
    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.0.hint = Some(hint.into());
        self
    }

    pub fn details(&self) -> &ErrorDetails {
        &self.0
    }
}

impl fmt::Display for MidwayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.0.code, self.0.message)
    }
}

impl std::error::Error for MidwayError {}

impl From<PathsError> for MidwayError {
    fn from(error: PathsError) -> Self {
        use ErrorCode::{InvalidConfig, UnsafeConfigPath};
        // Raw values, paths and OS error messages may contain secrets.
        let (code, message) = match error {
            PathsError::MissingEnv { .. } => (InvalidConfig, "Missing required isolation variable"),
            PathsError::InvalidEnvValue { .. } => {
                (InvalidConfig, "Invalid isolation variable value")
            }
            PathsError::InvalidPath { .. } => (InvalidConfig, "Invalid configured path"),
            PathsError::HostRuntimeDisabled => (InvalidConfig, "Host runtime access is disabled"),
            PathsError::Io { .. } => (InvalidConfig, "Cannot inspect configured path"),
            PathsError::OutsideIsolationRoot { .. } => {
                (UnsafeConfigPath, "Path is outside the isolation root")
            }
        };
        Self::new(code, message)
    }
}
