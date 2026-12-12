//! Midway local control-plane CLI entrypoint.

use std::ffi::OsStr;
use std::io::Write;
use std::process::ExitCode;

use clap::error::ErrorKind;
use clap::{Parser, Subcommand};
use midway_core::{Envelope, ErrorCode, MidwayError};

mod cmd;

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

fn cli_error_from_clap(err: &clap::Error) -> MidwayError {
    let message = if err.kind() == ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand {
        "a subcommand is required".to_owned()
    } else {
        let raw = err.to_string();
        let first_line = raw.trim().lines().next().unwrap_or("invalid CLI arguments");
        let stripped = first_line
            .strip_prefix("error: ")
            .unwrap_or(first_line)
            .trim();
        if stripped.is_empty() {
            "invalid CLI arguments".to_owned()
        } else {
            stripped.to_owned()
        }
    };

    MidwayError::new(ErrorCode::InvalidArguments, message)
        .with_hint("Run `midway --help` for valid options and subcommands.")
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
    writeln!(handle, "{line}").map_err(|err| {
        MidwayError::new(
            ErrorCode::Internal,
            format!("failed to write CLI output to stdout: {err}"),
        )
    })
}

fn emit_error(err: &MidwayError, json_mode: bool) -> ExitCode {
    let details = err.details();
    if json_mode {
        match serde_json::to_string(&Envelope::err(err)) {
            Ok(json) => {
                if write_stdout_line(&json).is_err() {
                    return ExitCode::from(ErrorCode::Internal.entry().exit_code);
                }
            }
            Err(ser_err) => {
                let mut stderr = std::io::stderr().lock();
                let _ = writeln!(
                    stderr,
                    "error[{}]: failed to serialize error envelope: {ser_err}",
                    ErrorCode::Internal.entry().code
                );
                return ExitCode::from(ErrorCode::Internal.entry().exit_code);
            }
        }
    } else {
        let mut stderr = std::io::stderr().lock();
        let _ = writeln!(stderr, "error[{}]: {}", details.code, details.message);
        if let Some(hint) = &details.hint {
            let _ = writeln!(stderr, "hint: {hint}");
        }
    }
    ExitCode::from(details.exit_code)
}
