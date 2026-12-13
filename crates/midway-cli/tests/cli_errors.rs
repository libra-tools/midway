//! Unified CLI error rendering, exit-code, and redaction checks (FB-20).

use std::error::Error;
use std::fs;
use std::process::{Command, ExitCode, Output, Stdio};

#[allow(dead_code)]
#[path = "../src/output/error.rs"]
mod output_error;

use midway_core::{ErrorCode, RedactedString};
use midway_core::{MidwayError, MidwayPaths};
use serde_json::Value;
use tempfile::TempDir;

const SECRET: &str = "midway-secret-sentinel-fb20-9f3a";
const OFFLINE_HINT: &str = "Start the daemon with midway daemon serve, then retry.";

type TestResult = Result<(), Box<dyn Error>>;

struct Fixture {
    _temp: TempDir,
    paths: MidwayPaths,
}

fn fixture(config: &str) -> Result<Fixture, Box<dyn Error>> {
    #[cfg(unix)]
    let temp = TempDir::new_in("/tmp")?;
    #[cfg(windows)]
    let temp = TempDir::new()?;
    let name = temp.path().file_name().ok_or("missing temp name")?;
    let paths = MidwayPaths::isolated_for_test(temp.path(), &name.to_string_lossy())?;
    fs::write(&paths.config_path, config)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&paths.home, fs::Permissions::from_mode(0o700))?;
        fs::set_permissions(&paths.config_path, fs::Permissions::from_mode(0o600))?;
        assert!(paths.socket_path.as_os_str().len() < 100);
    }
    Ok(Fixture { _temp: temp, paths })
}

fn cli(paths: &MidwayPaths) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_midway"));
    cmd.current_dir(&paths.home)
        .env("MIDWAY_HOME", &paths.home)
        .env("MIDWAY_CONFIG_PATH", &paths.config_path)
        .env("MIDWAY_SOCKET_PATH", &paths.socket_path)
        .env("MIDWAY_DISABLE_HOST_RUNTIME", "1");
    cmd
}

fn run(paths: &MidwayPaths, args: &[&str]) -> Result<Output, Box<dyn Error>> {
    Ok(cli(paths).args(args).output()?)
}

fn error_payload(output: &Output, exit_code: i32) -> Value {
    assert_eq!(output.status.code(), Some(exit_code), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let stdout = String::from_utf8(output.stdout.clone()).expect("stdout UTF-8");
    assert!(stdout.ends_with('\n'), "stdout must end with one newline");
    assert_eq!(stdout.lines().count(), 1, "stdout must contain one line");
    let payload: Value = serde_json::from_str(stdout.trim_end()).expect("valid JSON envelope");
    assert_eq!(payload["schema_version"].as_str(), Some("1"));
    assert_eq!(payload["ok"].as_bool(), Some(false));
    assert!(payload.get("data").is_none());
    payload
}

fn assert_no_secret(stdout: &[u8], stderr: &[u8]) {
    let stdout = String::from_utf8_lossy(stdout);
    let stderr = String::from_utf8_lossy(stderr);
    assert!(
        !stdout.contains(SECRET),
        "secret leaked to stdout: {stdout:?}"
    );
    assert!(
        !stderr.contains(SECRET),
        "secret leaked to stderr: {stderr:?}"
    );
}

fn render(err: &MidwayError, json_mode: bool) -> (ExitCode, Vec<u8>, Vec<u8>) {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit = output_error::render_error(err, json_mode, &mut stdout, &mut stderr);
    (exit, stdout, stderr)
}

fn closed_stdout(args: &[&str]) -> Result<Output, Box<dyn Error>> {
    let (reader, writer) = std::io::pipe()?;
    drop(reader);
    Ok(Command::new(env!("CARGO_BIN_EXE_midway"))
        .args(args)
        .stdout(Stdio::from(writer))
        .stderr(Stdio::piped())
        .output()?)
}

#[test]
fn offline_exit() -> TestResult {
    let fixture = fixture("")?;
    let output = run(&fixture.paths, &["daemon", "status"])?;
    assert_eq!(output.status.code(), Some(20), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8(output.stderr)?;
    assert!(stderr.starts_with("error[MW-IPC-002]:"), "{stderr:?}");
    Ok(())
}

#[test]
fn offline_code() -> TestResult {
    let fixture = fixture("")?;
    let output = run(&fixture.paths, &["daemon", "status", "--json"])?;
    let payload = error_payload(&output, 20);
    assert_eq!(payload["error"]["code"].as_str(), Some("MW-IPC-002"));
    assert_eq!(payload["error"]["category"].as_str(), Some("Ipc"));
    assert_eq!(payload["error"]["retryable"].as_bool(), Some(true));
    Ok(())
}

#[test]
fn config_exit() -> TestResult {
    let fixture = fixture("[broken")?;
    let output = run(&fixture.paths, &["daemon", "status"])?;
    assert_eq!(output.status.code(), Some(10), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8(output.stderr)?;
    assert!(stderr.starts_with("error[MW-CFG-001]:"), "{stderr:?}");
    Ok(())
}

#[test]
fn config_code() -> TestResult {
    let fixture = fixture("[broken")?;
    let output = run(&fixture.paths, &["daemon", "status", "--json"])?;
    let payload = error_payload(&output, 10);
    assert_eq!(payload["error"]["code"].as_str(), Some("MW-CFG-001"));
    assert_eq!(payload["error"]["category"].as_str(), Some("Config"));
    assert_eq!(payload["error"]["retryable"].as_bool(), Some(false));
    assert!(payload["error"]["hint"].is_null());

    let outside = TempDir::new()?;
    let outside_config = outside.path().join("outside-config.toml");
    fs::write(&outside_config, "")?;
    let output = cli(&fixture.paths)
        .env("MIDWAY_CONFIG_PATH", &outside_config)
        .args(["daemon", "status", "--json"])
        .output()?;
    let payload = error_payload(&output, 10);
    assert_eq!(payload["error"]["code"].as_str(), Some("MW-CFG-002"));
    assert_eq!(payload["error"]["category"].as_str(), Some("Config"));
    assert_eq!(payload["error"]["retryable"].as_bool(), Some(false));
    Ok(())
}

#[test]
fn fault_exit() -> TestResult {
    let output = closed_stdout(&["version"])?;
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8(output.stderr)?;
    assert!(stderr.contains("error[MW-CORE-001]:"), "{stderr:?}");

    let err = MidwayError::new(ErrorCode::Internal, "Internal failure");
    let (exit, stdout, stderr) = render(&err, false);
    assert_eq!(exit, ExitCode::from(1));
    assert!(stdout.is_empty());
    assert_eq!(
        String::from_utf8(stderr)?,
        "error[MW-CORE-001]: Internal failure\n"
    );
    Ok(())
}

#[test]
fn fault_code() -> TestResult {
    let err = MidwayError::new(ErrorCode::Internal, "Internal failure");
    let (exit, stdout, stderr) = render(&err, true);
    assert_eq!(exit, ExitCode::from(1));
    assert!(stderr.is_empty());
    let stdout_text = String::from_utf8(stdout)?;
    assert!(stdout_text.ends_with('\n'));
    assert_eq!(stdout_text.lines().count(), 1);
    let payload: Value = serde_json::from_str(stdout_text.trim_end())?;
    assert_eq!(payload["schema_version"].as_str(), Some("1"));
    assert_eq!(payload["ok"].as_bool(), Some(false));
    assert!(payload.get("data").is_none());
    assert_eq!(payload["error"]["code"].as_str(), Some("MW-CORE-001"));
    assert_eq!(payload["error"]["category"].as_str(), Some("Core"));
    assert_eq!(payload["error"]["retryable"].as_bool(), Some(false));
    assert!(payload["error"]["hint"].is_null());

    let output = closed_stdout(&["version", "--json"])?;
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8(output.stderr)?;
    assert_eq!(
        stderr,
        "error[MW-CORE-001]: Failed to write CLI error output\n"
    );
    assert!(!stderr.contains("panicked"), "{stderr:?}");
    Ok(())
}

#[test]
fn redact() -> TestResult {
    let fixture = fixture(&format!("token = \"{SECRET}\"\n[broken"))?;
    for args in [
        &["daemon", "status"][..],
        &["daemon", "status", "--json"][..],
    ] {
        let output = run(&fixture.paths, args)?;
        assert_no_secret(&output.stdout, &output.stderr);
    }

    let unknown = format!("--unknown-flag={SECRET}");
    for args in [&[unknown.as_str()][..], &[unknown.as_str(), "--json"][..]] {
        let output = run(&fixture.paths, args)?;
        assert_no_secret(&output.stdout, &output.stderr);
    }

    let redacted = RedactedString::new(SECRET);
    assert_eq!(redacted.to_string(), "[REDACTED]");
    assert_eq!(format!("{redacted:?}"), "[REDACTED]");
    let errors = [
        MidwayError::redacted_message(
            ErrorCode::Internal,
            &format!("token={SECRET} failed"),
            &[SECRET],
        ),
        MidwayError::new(ErrorCode::Internal, format!("token={redacted} failed")),
    ];
    for err in &errors {
        for json_mode in [false, true] {
            let (_, stdout, stderr) = render(err, json_mode);
            assert_no_secret(&stdout, &stderr);
            let combined = format!(
                "{}{}",
                String::from_utf8_lossy(&stdout),
                String::from_utf8_lossy(&stderr)
            );
            assert!(combined.contains("[REDACTED]"), "{combined:?}");
        }
    }
    Ok(())
}

#[test]
fn hint() -> TestResult {
    let fixture = fixture("")?;
    let human = run(&fixture.paths, &["daemon", "status"])?;
    assert_eq!(human.status.code(), Some(20), "{human:?}");
    assert!(human.stdout.is_empty(), "{human:?}");
    let stderr = String::from_utf8(human.stderr)?;
    assert!(
        stderr
            .lines()
            .any(|line| line == format!("hint: {OFFLINE_HINT}")),
        "{stderr:?}"
    );

    let json = run(&fixture.paths, &["--json", "daemon", "status"])?;
    let payload = error_payload(&json, 20);
    let hint = payload["error"]["hint"].as_str().expect("offline hint");
    assert!(hint.contains("midway daemon serve"), "{hint:?}");
    assert!(hint.contains("retry"), "{hint:?}");
    assert_eq!(hint, OFFLINE_HINT);
    Ok(())
}
