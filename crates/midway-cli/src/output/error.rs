//! Safe, unified rendering for CLI errors.

use std::io::Write;
use std::process::ExitCode;

use clap::error::ErrorKind;
use midway_core::{Envelope, ErrorCode, MidwayError};

const CLI_USAGE_HINT: &str = "Run with --help for usage.";
const OFFLINE_HINT: &str = "Start the daemon with midway daemon serve, then retry.";
const ERROR_OUTPUT_FAILURE: &str = "error[MW-CORE-001]: Failed to write CLI error output\n";

enum NormalizedError<'a> {
    Borrowed(&'a MidwayError),
    OfflineWithHint(MidwayError),
}

impl NormalizedError<'_> {
    fn as_ref(&self) -> &MidwayError {
        match self {
            Self::Borrowed(err) => err,
            Self::OfflineWithHint(err) => err,
        }
    }
}

fn normalize_error(err: &MidwayError) -> NormalizedError<'_> {
    let details = err.details();
    if details.code == ErrorCode::DaemonUnreachable.entry().code && details.hint.is_none() {
        NormalizedError::OfflineWithHint(
            MidwayError::new(ErrorCode::DaemonUnreachable, details.message.clone())
                .with_hint(OFFLINE_HINT),
        )
    } else {
        NormalizedError::Borrowed(err)
    }
}

pub(crate) fn cli_error_from_clap(err: &clap::Error) -> MidwayError {
    let message = match err.kind() {
        ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        | ErrorKind::MissingRequiredArgument
        | ErrorKind::MissingSubcommand => "Missing required argument or subcommand",
        ErrorKind::UnknownArgument | ErrorKind::InvalidSubcommand => {
            "Unknown command-line option or subcommand"
        }
        ErrorKind::InvalidValue | ErrorKind::ValueValidation => {
            "Invalid value for command-line option"
        }
        ErrorKind::TooManyValues | ErrorKind::TooFewValues | ErrorKind::WrongNumberOfValues => {
            "Invalid number of values for command-line option"
        }
        ErrorKind::ArgumentConflict => "Conflicting command-line arguments",
        _ => "Invalid command-line arguments",
    };
    MidwayError::new(ErrorCode::InvalidArguments, message).with_hint(CLI_USAGE_HINT)
}

pub(crate) fn render_error(
    err: &MidwayError,
    json_mode: bool,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> ExitCode {
    let normalized = normalize_error(err);
    let err = normalized.as_ref();
    let details = err.details();

    if json_mode {
        let Ok(json) = serde_json::to_string(&Envelope::err(err)) else {
            return error_output_failure(stderr);
        };
        if writeln!(stdout, "{json}")
            .and_then(|()| stdout.flush())
            .is_err()
        {
            return error_output_failure(stderr);
        }
    } else {
        let result = (|| {
            writeln!(stderr, "error[{}]: {}", details.code, details.message)?;
            if let Some(hint) = &details.hint {
                writeln!(stderr, "hint: {hint}")?;
            }
            stderr.flush()
        })();
        if result.is_err() {
            return ExitCode::from(details.exit_code);
        }
    }

    ExitCode::from(details.exit_code)
}

pub(crate) fn emit_error(err: &MidwayError, json_mode: bool) -> ExitCode {
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    render_error(err, json_mode, &mut stdout, &mut stderr)
}

fn error_output_failure(stderr: &mut dyn Write) -> ExitCode {
    let _ = stderr.write_all(ERROR_OUTPUT_FAILURE.as_bytes());
    ExitCode::from(ErrorCode::Internal.entry().exit_code)
}
