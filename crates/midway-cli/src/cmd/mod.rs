//! CLI subcommand modules.
//!
//! Register new daemon subcommands here alongside `serve` and `status`.

pub(crate) mod daemon;
pub(crate) mod events;
pub(crate) mod status;
pub(crate) mod version;

use clap::{Args, Subcommand};
use midway_core::MidwayError;

/// Output a command wants `main` to emit.
///
/// Streaming and foreground commands write their own records and return
/// [`CommandOutput::Rendered`] so `main` does not add a second line.
pub(crate) enum CommandOutput {
    /// One complete record, without a trailing newline.
    Line(String),
    /// The command already flushed everything it intends to print.
    Rendered,
}

/// Arguments for `midway daemon`.
#[derive(Debug, Args)]
pub(crate) struct DaemonArgs {
    #[command(subcommand)]
    command: DaemonCommand,
}

/// Subcommands under `midway daemon`.
#[derive(Debug, Subcommand)]
pub(crate) enum DaemonCommand {
    /// Run the local daemon in the foreground.
    Serve(daemon::ServeArgs),
    /// Follow daemon events or replay retained history.
    Events(events::EventsArgs),
    /// Query the running daemon's readiness, PID, and local endpoint.
    Status,
}

/// Dispatches one `midway daemon` leaf.
pub(crate) fn run(json: bool, args: DaemonArgs) -> Result<CommandOutput, MidwayError> {
    match args.command {
        DaemonCommand::Serve(serve_args) => {
            daemon::run(json, serve_args)?;
            Ok(CommandOutput::Rendered)
        }
        DaemonCommand::Events(args) => events::run(json, args),
        DaemonCommand::Status => status::run(json).map(CommandOutput::Line),
    }
}
