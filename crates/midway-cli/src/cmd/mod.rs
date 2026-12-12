//! CLI subcommand modules.
//!
//! `DaemonCommand` is the extension point for later leaves (`status`, `events`).
//! Those leaves register here and do not need to reopen `daemon.rs`.

pub(crate) mod daemon;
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
}

/// Dispatches one `midway daemon` leaf.
pub(crate) fn run(json: bool, args: DaemonArgs) -> Result<CommandOutput, MidwayError> {
    match args.command {
        DaemonCommand::Serve(serve_args) => {
            daemon::run(json, serve_args)?;
            Ok(CommandOutput::Rendered)
        }
    }
}
