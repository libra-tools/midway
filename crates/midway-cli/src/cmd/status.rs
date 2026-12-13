//! `midway daemon status` queries an existing daemon in one round trip.

use midway_core::config::load_toml;
use midway_core::{Envelope, ErrorCode, MidwayError, MidwayPaths};
use midway_daemon::{DaemonClient, DaemonReply, MAX_PROTOCOL_VERSION, ServerError};
use serde::Serialize;

#[derive(Serialize)]
struct StatusData {
    protocol_version: u32,
    pid: u32,
    endpoint: String,
    ready: bool,
}

/// Validate local configuration before opening the authenticated connection.
pub(crate) fn run(json: bool) -> Result<String, MidwayError> {
    let paths = MidwayPaths::from_env()?;
    paths.ensure_isolated_config_path()?;
    load_toml(&paths.config_path)?;

    let mut client = DaemonClient::connect(&paths)?;
    let status = match client.query_status("cli-status", MAX_PROTOCOL_VERSION)? {
        DaemonReply::Status {
            protocol_version,
            pid,
            endpoint,
            ready,
        } => StatusData {
            protocol_version,
            pid,
            endpoint,
            ready,
        },
        DaemonReply::Unsupported { min, max, .. } => {
            return Err(MidwayError::new(
                ErrorCode::UnsupportedProtocol,
                format!(
                    "Daemon supports IPC versions {min} through {max}, requested {MAX_PROTOCOL_VERSION}"
                ),
            ));
        }
        DaemonReply::Hello { .. } => return Err(ServerError::Protocol.into()),
    };

    if json {
        serde_json::to_string(&Envelope::ok(status)).map_err(|err| {
            MidwayError::new(
                ErrorCode::Internal,
                format!("failed to serialize status envelope: {err}"),
            )
        })
    } else {
        let state = if status.ready { "ready" } else { "not-ready" };
        Ok(format!(
            "{state} pid={} endpoint={}",
            status.pid, status.endpoint
        ))
    }
}
