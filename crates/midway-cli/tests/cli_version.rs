//! CLI version JSON envelope and invalid-argument exit/error checks (FB-02).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use midway_core::{Envelope, ErrorCode, MidwayError, MidwayPaths, SCHEMA_VERSION};
use serde_json::Value as JsonValue;
use tempfile::TempDir;
use toml::Value as TomlValue;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("midway-cli sits at crates/midway-cli under workspace root")
        .to_path_buf()
}

fn root_workspace_version() -> String {
    let manifest_path = workspace_root().join("Cargo.toml");
    let raw = fs::read_to_string(&manifest_path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", manifest_path.display()));
    let manifest = raw
        .parse::<TomlValue>()
        .unwrap_or_else(|err| panic!("failed to parse {}: {err}", manifest_path.display()));
    manifest
        .get("workspace")
        .and_then(|ws| ws.get("package"))
        .and_then(|pkg| pkg.get("version"))
        .and_then(TomlValue::as_str)
        .expect("[workspace.package].version must be a string in root Cargo.toml")
        .to_owned()
}

fn run_isolated_cli(args: &[&str], case_id: &str) -> (Output, TempDir) {
    let temp = TempDir::new().expect("create isolated TempDir");
    let home = temp.path().join("midway-home");
    let paths = MidwayPaths::isolated_for_test(&home, case_id)
        .expect("construct isolated MidwayPaths for CLI test");

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_midway"));
    cmd.args(args)
        .env("HOME", temp.path())
        .env("USERPROFILE", temp.path())
        .env("XDG_CONFIG_HOME", temp.path().join("xdg-config"))
        .env("XDG_DATA_HOME", temp.path().join("xdg-data"))
        .env("XDG_STATE_HOME", temp.path().join("xdg-state"))
        .env("APPDATA", temp.path().join("appdata"))
        .env("LOCALAPPDATA", temp.path().join("localappdata"))
        .env("MIDWAY_HOME", &paths.home)
        .env("MIDWAY_CONFIG_PATH", &paths.config_path)
        .env("MIDWAY_SOCKET_PATH", &paths.socket_path)
        .env("MIDWAY_DISABLE_HOST_RUNTIME", "1");

    let output = cmd.output().expect("execute midway binary");
    (output, temp)
}

#[test]
fn schema() {
    let root_version = root_workspace_version();

    let (output, temp) = run_isolated_cli(&["version", "--json"], "cli-schema");
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8(output.stdout).expect("stdout UTF-8");
    let stderr = String::from_utf8(output.stderr).expect("stderr UTF-8");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr:?}");

    let payload: JsonValue = serde_json::from_str(stdout.trim()).expect("valid JSON envelope");
    assert_eq!(payload["schema_version"].as_str(), Some(SCHEMA_VERSION));
    assert_eq!(payload["schema_version"].as_str(), Some("1"));
    assert_eq!(payload["ok"].as_bool(), Some(true));
    assert_eq!(
        payload["data"]["version"].as_str(),
        Some(root_version.as_str())
    );
    assert!(payload.get("error").is_none());

    let direct_ok = serde_json::to_value(Envelope::ok(serde_json::json!({
        "version": root_version,
    })))
    .expect("serialize Envelope::ok");
    assert_eq!(payload, direct_ok);

    let (help_out, help_temp) = run_isolated_cli(&["--help"], "cli-help");
    assert_eq!(help_out.status.code(), Some(0));
    assert!(!help_out.stdout.is_empty());
    assert!(help_out.stderr.is_empty());

    let (sub_help_out, sub_help_temp) =
        run_isolated_cli(&["version", "--help"], "cli-version-help");
    assert_eq!(sub_help_out.status.code(), Some(0));
    assert!(!sub_help_out.stdout.is_empty());
    assert!(sub_help_out.stderr.is_empty());

    assert_eq!(fs::read_dir(temp.path()).expect("read temp").count(), 0);
    assert_eq!(
        fs::read_dir(help_temp.path()).expect("read temp").count(),
        0
    );
    assert_eq!(
        fs::read_dir(sub_help_temp.path())
            .expect("read temp")
            .count(),
        0
    );
}

#[test]
fn arg_exit() {
    let cases: [(&[&str], &str); 4] = [
        (&["--no-such-flag"], "arg-exit-root"),
        (&["version", "--bad-flag"], "arg-exit-subcmd"),
        (&[], "arg-exit-empty"),
        (&["--no-such-flag", "--json"], "arg-exit-json"),
    ];

    for (args, case_id) in cases {
        let (output, temp) = run_isolated_cli(args, case_id);
        assert_eq!(
            output.status.code(),
            Some(2),
            "args {args:?} must exit with code 2, got {:?}",
            output.status
        );
        assert_eq!(
            fs::read_dir(temp.path()).expect("read temp").count(),
            0,
            "invalid CLI invocation {args:?} must not write files"
        );
    }
}

#[test]
fn arg_code() {
    for (args, case_id) in [
        (&["--no-such-flag"][..], "arg-code-human-root"),
        (&["version", "--bad-flag"][..], "arg-code-human-subcmd"),
    ] {
        let (output, temp) = run_isolated_cli(args, case_id);
        assert_eq!(output.status.code(), Some(2));
        let stdout = String::from_utf8(output.stdout).expect("stdout UTF-8");
        let stderr = String::from_utf8(output.stderr).expect("stderr UTF-8");
        assert!(stdout.is_empty(), "unexpected stdout: {stdout:?}");
        assert!(
            stderr.contains("MW-CLI-001"),
            "stderr must contain MW-CLI-001 for {args:?}, got {stderr:?}"
        );
        assert_eq!(fs::read_dir(temp.path()).expect("read temp").count(), 0);
    }

    for (args, case_id) in [
        (&["--no-such-flag", "--json"][..], "arg-code-json-after"),
        (&["--json", "--no-such-flag"][..], "arg-code-json-before"),
        (
            &["version", "--bad-flag", "--json"][..],
            "arg-code-json-subcmd",
        ),
    ] {
        let (output, temp) = run_isolated_cli(args, case_id);
        assert_eq!(output.status.code(), Some(2));
        let stdout = String::from_utf8(output.stdout).expect("stdout UTF-8");
        let stderr = String::from_utf8(output.stderr).expect("stderr UTF-8");
        assert!(stderr.is_empty(), "unexpected stderr: {stderr:?}");

        let payload: JsonValue =
            serde_json::from_str(stdout.trim()).expect("valid error JSON envelope");
        assert_eq!(payload["schema_version"].as_str(), Some(SCHEMA_VERSION));
        assert_eq!(payload["ok"].as_bool(), Some(false));
        assert!(payload.get("data").is_none());
        assert_eq!(payload["error"]["code"].as_str(), Some("MW-CLI-001"));
        assert_eq!(payload["error"]["category"].as_str(), Some("Cli"));
        assert_eq!(payload["error"]["retryable"].as_bool(), Some(false));
        assert!(
            payload["error"]["message"]
                .as_str()
                .is_some_and(|msg| !msg.is_empty()),
            "error.message must be non-empty: {payload}"
        );
        assert!(
            payload["error"]["hint"]
                .as_str()
                .is_some_and(|hint| !hint.is_empty()),
            "error.hint must be non-empty: {payload}"
        );
        assert_eq!(fs::read_dir(temp.path()).expect("read temp").count(), 0);
    }

    let core_err =
        MidwayError::new(ErrorCode::InvalidArguments, "bad flag").with_hint("check help");
    let direct_err =
        serde_json::to_value(Envelope::err(&core_err)).expect("serialize Envelope::err");
    assert_eq!(direct_err["schema_version"].as_str(), Some("1"));
    assert_eq!(direct_err["ok"].as_bool(), Some(false));
    assert_eq!(direct_err["error"]["code"].as_str(), Some("MW-CLI-001"));
    assert_eq!(direct_err["error"]["category"].as_str(), Some("Cli"));
    assert_eq!(direct_err["error"]["retryable"].as_bool(), Some(false));
    assert_eq!(direct_err["error"]["hint"].as_str(), Some("check help"));
}
