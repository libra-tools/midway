//! Midway local control-plane CLI entrypoint.

use std::ffi::OsStr;
use std::io::Write;
use std::process::ExitCode;

use clap::error::ErrorKind;
use clap::{Parser, Subcommand};
use midway_core::{ErrorCode, MidwayError};

mod cmd;
mod output;

use output::error::{cli_error_from_clap, emit_error};

#[derive(Debug, Parser)]
#[command(name = "midway", version, about = "Midway local control plane CLI")]
struct Cli {
    /// Emit machine-readable JSON envelope output.
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Display Midway CLI version information.
    Version(cmd::version::VersionArgs),
    /// Control the local Midway daemon.
    Daemon(cmd::DaemonArgs),
}

fn main() -> ExitCode {
    run()
}

fn run() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => return handle_clap_error(&err),
    };
    let json = cli.json;
    let output = match cli.command {
        Commands::Version(_) => cmd::version::run(json).map(cmd::CommandOutput::Line),
        Commands::Daemon(args) => cmd::run(json, args),
    };

    match output {
        Ok(cmd::CommandOutput::Line(line)) => match write_stdout_line(&line) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => emit_error(&err, json),
        },
        Ok(cmd::CommandOutput::Rendered) => ExitCode::SUCCESS,
        Err(err) => emit_error(&err, json),
    }
}

fn handle_clap_error(err: &clap::Error) -> ExitCode {
    match err.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
            if err.print().is_err() {
                return ExitCode::from(ErrorCode::Internal.entry().exit_code);
            }
            ExitCode::SUCCESS
        }
        _ => {
            let cli_err = cli_error_from_clap(err);
            let json_mode = wants_json_from_args(std::env::args_os().skip(1));
            emit_error(&cli_err, json_mode)
        }
    }
}

fn wants_json_from_args<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    for arg in args {
        let arg = arg.as_ref();
        if arg == "--" {
            break;
        }
        if arg == "--json" {
            return true;
        }
    }
    false
}

fn write_stdout_line(line: &str) -> Result<(), MidwayError> {
    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    writeln!(handle, "{line}")
        .and_then(|()| handle.flush())
        .map_err(|_| MidwayError::new(ErrorCode::Internal, "Failed to write CLI output"))
}
