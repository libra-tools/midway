//! End-to-end checks for the one-request `midway daemon status` command (FB-07).

use std::fs;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use midway_core::MidwayPaths;
use midway_daemon::{
    DaemonClient, DaemonRequest, InstanceRecord, RequestLog, ServeOptions, ServerHandle, serve,
};
use serde_json::{Value, json};
use tempfile::TempDir;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn fixture() -> Result<(TempDir, MidwayPaths)> {
    #[cfg(unix)]
    let temp = TempDir::new_in("/tmp")?;
    #[cfg(windows)]
    let temp = TempDir::new()?;
    let name = temp.path().file_name().ok_or("missing temp name")?;
    let paths = MidwayPaths::isolated_for_test(temp.path(), &name.to_string_lossy())?;
    fs::write(&paths.config_path, "")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&paths.home, fs::Permissions::from_mode(0o700))?;
        fs::set_permissions(&paths.config_path, fs::Permissions::from_mode(0o600))?;
        assert!(paths.socket_path.as_os_str().len() < 100);
    }
    Ok((temp, paths))
}

fn start(paths: &MidwayPaths, options: ServeOptions) -> Result<ServerHandle> {
    let handle = serve(paths, options)?;
    handle.wait_ready(Duration::from_secs(10))?;
    Ok(handle)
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

fn success(paths: &MidwayPaths, args: &[&str]) -> Result<String> {
    let output = cli(paths).args(args).output()?;
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let stdout = String::from_utf8(output.stdout)?;
    assert!(stdout.ends_with('\n'));
    assert_eq!(stdout.lines().count(), 1);
    Ok(stdout)
}

fn failure(paths: &MidwayPaths, exit_code: i32, code: &str) -> Result<()> {
    let output = cli(paths).args(["daemon", "status"]).output()?;
    assert_eq!(output.status.code(), Some(exit_code), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8(output.stderr)?;
    assert!(stderr.starts_with(&format!("error[{code}]:")), "{stderr}");
    assert!(!InstanceRecord::path(paths).try_exists()?);
    #[cfg(unix)]
    assert!(!paths.socket_path.try_exists()?);
    assert!(DaemonClient::connect(paths).is_err());
    Ok(())
}

#[test]
fn exit() -> Result<()> {
    let (_home, paths) = fixture()?;
    let server = start(&paths, ServeOptions::new())?;
    success(&paths, &["daemon", "status"])?;
    server.shutdown()?;

    let (_offline, offline) = fixture()?;
    failure(&offline, 20, "MW-IPC-002")?;

    let (_invalid, mut invalid) = fixture()?;
    fs::write(&invalid.config_path, "[broken")?;
    failure(&invalid, 10, "MW-CFG-001")?;
    invalid.config_path = offline.config_path;
    failure(&invalid, 10, "MW-CFG-002")
}

#[test]
fn schema() -> Result<()> {
    let (_home, paths) = fixture()?;
    let server = start(&paths, ServeOptions::new())?;
    let expected = json!({
        "schema_version": "1",
        "ok": true,
        "data": {
            "protocol_version": 1,
            "pid": server.pid(),
            "endpoint": server.endpoint(),
            "ready": true
        }
    });
    for args in [
        ["--json", "daemon", "status"],
        ["daemon", "status", "--json"],
    ] {
        let stdout = success(&paths, &args)?;
        assert_eq!(serde_json::from_str::<Value>(&stdout)?, expected);
    }
    server.shutdown()?;
    Ok(())
}

#[test]
fn rpc() -> Result<()> {
    let (_home, paths) = fixture()?;
    let log = Arc::new(RequestLog::new());
    let server = start(
        &paths,
        ServeOptions::new().with_request_log(Arc::clone(&log)),
    )?;
    success(&paths, &["daemon", "status"])?;
    server.shutdown()?;
    assert_eq!(log.snapshot(), [DaemonRequest::Status { version: 1 }]);
    Ok(())
}

#[test]
fn human() -> Result<()> {
    let (_home, paths) = fixture()?;
    let server = start(&paths, ServeOptions::new())?;
    let stdout = success(&paths, &["daemon", "status"])?;
    assert_eq!(
        stdout,
        format!(
            "ready pid={} endpoint={}\n",
            server.pid(),
            server.endpoint()
        )
    );
    server.shutdown()?;
    Ok(())
}

#[test]
fn pid() -> Result<()> {
    let (_home, paths) = fixture()?;
    let server = start(&paths, ServeOptions::new())?;
    let stdout = success(&paths, &["daemon", "status"])?;
    assert_eq!(server.pid(), std::process::id());
    assert!(stdout.starts_with(&format!("ready pid={} ", std::process::id())));
    server.shutdown()?;
    Ok(())
}

#[test]
fn endpoint() -> Result<()> {
    let (_home, paths) = fixture()?;
    let server = start(&paths, ServeOptions::new())?;
    let stdout = success(&paths, &["daemon", "status"])?;
    #[cfg(unix)]
    assert_eq!(
        fs::canonicalize(&paths.socket_path)?,
        std::path::Path::new(server.endpoint())
    );
    #[cfg(windows)]
    {
        assert!(server.endpoint().starts_with(r"\\.\pipe\midway-test-"));
        assert_eq!(paths.socket_path.to_str(), Some(server.endpoint()));
    }
    assert!(stdout.ends_with(&format!(" endpoint={}\n", server.endpoint())));
    server.shutdown()?;
    Ok(())
}
