//! `midway version` subcommand implementation.

use clap::Args;
use midway_core::{Envelope, ErrorCode, MidwayError};
use serde::Serialize;

/// Arguments for the `version` subcommand.
#[derive(Debug, Clone, Copy, Args)]
pub(crate) struct VersionArgs {}

/// Structured payload for `midway version --json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct VersionData {
    pub(crate) version: String,
}

/// Renders the CLI version output in human or JSON envelope form.
pub(crate) fn run(json: bool) -> Result<String, MidwayError> {
    let version = env!("CARGO_PKG_VERSION").to_string();
    if json {
        let envelope = Envelope::ok(VersionData { version });
        serde_json::to_string(&envelope).map_err(|err| {
            MidwayError::new(
                ErrorCode::Internal,
                format!("failed to serialize version envelope: {err}"),
            )
        })
    } else {
        Ok(format!("midway {version}"))
    }
}
