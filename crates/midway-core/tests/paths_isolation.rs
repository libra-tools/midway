//! Isolation, workspace metadata, and lint inheritance checks for `midway-core`.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use midway_core::{MidwayPaths, PathsError};
use tempfile::TempDir;

const ENV_HOME: &str = "MIDWAY_HOME";
const ENV_CONFIG: &str = "MIDWAY_CONFIG_PATH";
const ENV_SOCKET: &str = "MIDWAY_SOCKET_PATH";
const ENV_DISABLE_RUNTIME: &str = "MIDWAY_DISABLE_HOST_RUNTIME";
const TRACKED_ENV_VARS: [&str; 4] = [ENV_HOME, ENV_CONFIG, ENV_SOCKET, ENV_DISABLE_RUNTIME];

static ENV_LOCK: Mutex<()> = Mutex::new(());

struct EnvGuard {
    _lock: MutexGuard<'static, ()>,
    _temp_fallback: Option<TempDir>,
    saved: Vec<(&'static str, Option<OsString>)>,
}

impl EnvGuard {
    fn lock_only() -> MutexGuard<'static, ()> {
        match ENV_LOCK.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    fn capture() -> Self {
        let lock = Self::lock_only();
        let saved = TRACKED_ENV_VARS
            .iter()
            .map(|&name| (name, std::env::var_os(name)))
            .collect();
        Self {
            _lock: lock,
            _temp_fallback: None,
            saved,
        }
    }

    fn set(&mut self, name: &'static str, value: impl AsRef<std::ffi::OsStr>) {
        // SAFETY: All tests touching process environment variables acquire `ENV_LOCK`,
        // and cargo-nextest executes each integration test in an isolated process.
        unsafe {
            std::env::set_var(name, value);
        }
    }

    fn remove(&mut self, name: &'static str) {
        // SAFETY: All tests touching process environment variables acquire `ENV_LOCK`,
        // and cargo-nextest executes each integration test in an isolated process.
        unsafe {
            std::env::remove_var(name);
        }
    }

    fn ensure_isolated_vars_except(&mut self, missing: Option<&'static str>) {
        let needs_fallback = [ENV_HOME, ENV_CONFIG, ENV_SOCKET]
            .into_iter()
            .filter(|&var| Some(var) != missing)
            .any(|var| std::env::var_os(var).map(|v| v.is_empty()).unwrap_or(true));

        if needs_fallback {
            let dir = TempDir::new().expect("create temporary isolation fallback dir");
            let home = dir.path().join("midway-home");
            if missing != Some(ENV_HOME) {
                self.set(ENV_HOME, &home);
            }
            if missing != Some(ENV_CONFIG) {
                self.set(ENV_CONFIG, home.join("config.toml"));
            }
            if missing != Some(ENV_SOCKET) {
                self.set(ENV_SOCKET, home.join("midway.sock"));
            }
            self._temp_fallback = Some(dir);
        }

        if let Some(var) = missing {
            self.remove(var);
        }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        for (name, old_val) in &self.saved {
            // SAFETY: Restoring original process environment while holding `ENV_LOCK`.
            unsafe {
                match old_val {
                    Some(val) => std::env::set_var(name, val),
                    None => std::env::remove_var(name),
                }
            }
        }
    }
}

fn crate_manifest_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("midway-core sits at crates/midway-core under workspace root")
        .to_path_buf()
}

fn workspace_manifest_path() -> PathBuf {
    workspace_root().join("Cargo.toml")
}

#[cfg(unix)]
fn source_env_example_in_bash(
    env_example: &Path,
    path_prefix: Option<&Path>,
) -> (String, String, String, String) {
    use std::process::Command;

    let mut cmd = Command::new("bash");
    cmd.arg("-c")
        .arg(
            "set -euo pipefail; source \"$1\"; printf '%s\\n%s\\n%s\\n%s\\n' \"$MIDWAY_HOME\" \"$MIDWAY_CONFIG_PATH\" \"$MIDWAY_SOCKET_PATH\" \"$MIDWAY_DISABLE_HOST_RUNTIME\"",
        )
        .arg("_")
        .arg(env_example)
        .env_remove("MIDWAY_TEST_ID")
        .env_remove("MIDWAY_TEST_ROOT")
        .env_remove(ENV_HOME)
        .env_remove(ENV_CONFIG)
        .env_remove(ENV_SOCKET)
        .env_remove(ENV_DISABLE_RUNTIME);

    if let Some(prefix) = path_prefix {
        let current_path = std::env::var_os("PATH").unwrap_or_default();
        let mut entries = vec![prefix.to_path_buf()];
        entries.extend(std::env::split_paths(&current_path));
        let joined = std::env::join_paths(entries).expect("join PATH with uname shim dir");
        cmd.env("PATH", joined);
    }

    let output = cmd.output().expect("run bash to source .env.test.example");
    assert!(
        output.status.success(),
        "bash sourcing .env.test.example failed: status={:?}, stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).expect("bash stdout must be valid UTF-8");
    let mut lines = stdout.lines();
    let home = lines.next().expect("MIDWAY_HOME line").to_owned();
    let config = lines.next().expect("MIDWAY_CONFIG_PATH line").to_owned();
    let socket = lines.next().expect("MIDWAY_SOCKET_PATH line").to_owned();
    let disable_runtime = lines
        .next()
        .expect("MIDWAY_DISABLE_HOST_RUNTIME line")
        .to_owned();
    assert!(
        lines.next().is_none(),
        "unexpected extra stdout: {stdout:?}"
    );

    (home, config, socket, disable_runtime)
}

fn toml_section_lines(content: &str, section_header: &str) -> Vec<String> {
    let mut in_section = false;
    let mut lines = Vec::new();

    for raw_line in content.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_section = line == section_header;
            continue;
        }
        if in_section {
            lines.push(line.to_owned());
        }
    }

    lines
}

fn section_contains_kv(section_lines: &[String], key: &str, expected_value: &str) -> bool {
    section_lines.iter().any(|line| {
        let Some((lhs, rhs)) = line.split_once('=') else {
            return false;
        };
        lhs.trim() == key && rhs.trim() == expected_value
    })
}

fn normalize_ws(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn root() {
    let root_toml =
        fs::read_to_string(workspace_manifest_path()).expect("read workspace Cargo.toml");

    let workspace_lines = toml_section_lines(&root_toml, "[workspace]");
    assert!(
        section_contains_kv(&workspace_lines, "resolver", "\"3\""),
        "workspace resolver must be \"3\""
    );

    let package_lines = toml_section_lines(&root_toml, "[workspace.package]");
    let package_version = package_lines
        .iter()
        .find_map(|line| {
            let (key, value) = line.split_once('=')?;
            if key.trim() != "version" {
                return None;
            }
            value.trim().strip_prefix('"')?.strip_suffix('"')
        })
        .expect("[workspace.package].version must be a quoted string");
    let version_segments = package_version.split('.').collect::<Vec<_>>();
    assert!(
        version_segments.len() == 3
            && version_segments.iter().all(|segment| {
                !segment.is_empty() && segment.bytes().all(|byte| byte.is_ascii_digit())
            }),
        "[workspace.package].version must be strict X.Y.Z semver, got {package_version:?}"
    );
    assert_eq!(
        package_version,
        env!("CARGO_PKG_VERSION"),
        "[workspace.package].version must match CARGO_PKG_VERSION"
    );
    assert!(
        section_contains_kv(&package_lines, "edition", "\"2024\""),
        "[workspace.package].edition must be \"2024\""
    );
    assert!(
        section_contains_kv(&package_lines, "license", "\"MIT\""),
        "[workspace.package].license must be \"MIT\""
    );

    let _lock = EnvGuard::lock_only();
    let paths = MidwayPaths::from_env()
        .expect("MidwayPaths::from_env must succeed when .env.test isolation vars are sourced");
    assert!(!paths.home.as_os_str().is_empty());
    assert!(!paths.config_path.as_os_str().is_empty());
    assert!(!paths.socket_path.as_os_str().is_empty());
    assert!(
        paths.disable_host_runtime,
        ".env.test must enable MIDWAY_DISABLE_HOST_RUNTIME=1"
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let env_example = workspace_root().join(".env.test.example");
        assert!(
            env_example.is_file(),
            ".env.test.example must exist at workspace root"
        );

        let (home_1, config_1, sock_1, disable_1) = source_env_example_in_bash(&env_example, None);
        let (home_2, config_2, sock_2, disable_2) = source_env_example_in_bash(&env_example, None);
        assert_eq!(disable_1, "1");
        assert_eq!(disable_2, "1");
        assert_ne!(
            sock_1, sock_2,
            "sourcing .env.test.example in independent bash environments must yield distinct MIDWAY_SOCKET_PATH values"
        );
        assert_ne!(home_1, home_2);
        assert_ne!(config_1, config_2);
        assert!(sock_1.ends_with("/midway.sock"), "unix socket: {sock_1}");
        assert!(sock_2.ends_with("/midway.sock"), "unix socket: {sock_2}");
        assert!(
            sock_1.len() < 104 && sock_2.len() < 104,
            "unix socket paths must satisfy macOS 104-byte sun_path limit: {sock_1}, {sock_2}"
        );

        let shim_dir = TempDir::new().expect("create TempDir for uname shim");
        let uname_shim = shim_dir.path().join("uname");
        fs::write(&uname_shim, "#!/bin/sh\necho MINGW64_NT-10.0\n")
            .expect("write uname shim script");
        fs::set_permissions(&uname_shim, fs::Permissions::from_mode(0o755))
            .expect("chmod uname shim executable");

        let (win_home_1, win_config_1, win_sock_1, win_disable_1) =
            source_env_example_in_bash(&env_example, Some(shim_dir.path()));
        let (win_home_2, win_config_2, win_sock_2, win_disable_2) =
            source_env_example_in_bash(&env_example, Some(shim_dir.path()));
        assert_eq!(win_disable_1, "1");
        assert_eq!(win_disable_2, "1");
        assert_ne!(
            win_sock_1, win_sock_2,
            "Windows bash environments sourcing .env.test.example must yield distinct pipe names"
        );
        assert_ne!(win_home_1, win_home_2);
        assert_ne!(win_config_1, win_config_2);
        assert!(
            win_sock_1.starts_with(r"\\.\pipe\midway-test-"),
            "unexpected Windows pipe path: {win_sock_1}"
        );
        assert!(
            win_sock_2.starts_with(r"\\.\pipe\midway-test-"),
            "unexpected Windows pipe path: {win_sock_2}"
        );
        assert_ne!(win_sock_1, r"\\.\pipe\midway-test-default");
        assert_ne!(win_sock_2, r"\\.\pipe\midway-test-default");
    }

    let pipe_a = MidwayPaths::unique_windows_pipe_name("case-a")
        .expect("unique_windows_pipe_name must succeed for case-a");
    let pipe_b = MidwayPaths::unique_windows_pipe_name("case-b")
        .expect("unique_windows_pipe_name must succeed for case-b");
    assert_eq!(pipe_a, r"\\.\pipe\midway-test-case-a");
    assert_eq!(pipe_b, r"\\.\pipe\midway-test-case-b");
    assert_ne!(pipe_a, pipe_b);
    assert_ne!(pipe_a, r"\\.\pipe\midway-test-default");
    assert!(matches!(
        MidwayPaths::unique_windows_pipe_name(""),
        Err(PathsError::InvalidPath { .. })
    ));
    assert!(matches!(
        MidwayPaths::unique_windows_pipe_name("   "),
        Err(PathsError::InvalidPath { .. })
    ));
    assert!(matches!(
        MidwayPaths::unique_windows_pipe_name(" case-a"),
        Err(PathsError::InvalidPath { .. })
    ));
    assert!(matches!(
        MidwayPaths::unique_windows_pipe_name(r"bad\id"),
        Err(PathsError::InvalidPath { .. })
    ));
    assert!(matches!(
        MidwayPaths::unique_windows_pipe_name("bad/id"),
        Err(PathsError::InvalidPath { .. })
    ));

    let iso_dir = TempDir::new().expect("create TempDir for isolated_for_test");
    let iso_a = MidwayPaths::isolated_for_test(&iso_dir.path().join("env-a"), "case-a")
        .expect("isolated_for_test case-a");
    let iso_b = MidwayPaths::isolated_for_test(&iso_dir.path().join("env-b"), "case-b")
        .expect("isolated_for_test case-b");
    assert!(iso_a.disable_host_runtime);
    assert!(iso_b.disable_host_runtime);
    assert_ne!(iso_a.socket_path, iso_b.socket_path);
    assert_eq!(iso_a.config_path, iso_a.home.join("config.toml"));
    assert!(iso_a.ensure_isolated_config_path().is_ok());
    if cfg!(windows) {
        assert_eq!(
            iso_a.socket_path,
            PathBuf::from(r"\\.\pipe\midway-test-case-a")
        );
        assert_eq!(
            iso_b.socket_path,
            PathBuf::from(r"\\.\pipe\midway-test-case-b")
        );
    } else {
        assert_eq!(iso_a.socket_path, iso_a.home.join("midway.sock"));
        assert_eq!(iso_b.socket_path, iso_b.home.join("midway.sock"));
    }
    assert!(matches!(
        MidwayPaths::isolated_for_test(iso_dir.path(), ""),
        Err(PathsError::InvalidPath { .. })
    ));
    assert!(matches!(
        MidwayPaths::isolated_for_test(Path::new("relative-root"), "case-c"),
        Err(PathsError::InvalidPath { .. })
    ));
}

#[test]
fn lint() {
    let root_toml =
        fs::read_to_string(workspace_manifest_path()).expect("read workspace Cargo.toml");
    let crate_toml =
        fs::read_to_string(crate_manifest_path()).expect("read midway-core Cargo.toml");

    let crate_lints = toml_section_lines(&crate_toml, "[lints]");
    assert!(
        section_contains_kv(&crate_lints, "workspace", "true"),
        "midway-core Cargo.toml must inherit [lints] workspace = true"
    );

    let crate_pkg = toml_section_lines(&crate_toml, "[package]");
    assert!(section_contains_kv(&crate_pkg, "version.workspace", "true"));
    assert!(section_contains_kv(&crate_pkg, "edition.workspace", "true"));

    let rust_lints = toml_section_lines(&root_toml, "[workspace.lints.rust]");
    assert!(
        section_contains_kv(&rust_lints, "unreachable_pub", "\"warn\""),
        "workspace rust lints must set unreachable_pub = \"warn\""
    );
    assert!(
        section_contains_kv(&rust_lints, "missing_debug_implementations", "\"warn\""),
        "workspace rust lints must set missing_debug_implementations = \"warn\""
    );

    let clippy_lints = toml_section_lines(&root_toml, "[workspace.lints.clippy]");
    assert!(
        clippy_lints.iter().any(|line| {
            let norm = normalize_ws(line);
            norm == "all = { level = \"warn\", priority = -1 }"
        }),
        "workspace clippy lints must configure all = {{ level = \"warn\", priority = -1 }}"
    );
    assert!(section_contains_kv(&clippy_lints, "dbg_macro", "\"deny\""));
    assert!(section_contains_kv(&clippy_lints, "todo", "\"deny\""));
    assert!(section_contains_kv(
        &clippy_lints,
        "unimplemented",
        "\"deny\""
    ));
}

#[test]
fn missing_home() {
    let mut guard = EnvGuard::capture();
    guard.ensure_isolated_vars_except(Some(ENV_HOME));

    let err = MidwayPaths::from_env().expect_err("missing MIDWAY_HOME must fail");
    assert!(
        matches!(err, PathsError::MissingEnv { var } if var == ENV_HOME),
        "unexpected error: {err:?}"
    );
    let msg = err.to_string();
    assert!(msg.contains("configuration error"), "message: {msg}");
    assert!(msg.contains(ENV_HOME), "message: {msg}");

    guard.set(ENV_HOME, "");
    let empty_err = MidwayPaths::from_env().expect_err("empty MIDWAY_HOME must fail");
    assert!(matches!(
        empty_err,
        PathsError::MissingEnv { var } if var == ENV_HOME
    ));
}

#[test]
fn missing_config() {
    let mut guard = EnvGuard::capture();
    guard.ensure_isolated_vars_except(Some(ENV_CONFIG));

    let err = MidwayPaths::from_env().expect_err("missing MIDWAY_CONFIG_PATH must fail");
    assert!(
        matches!(err, PathsError::MissingEnv { var } if var == ENV_CONFIG),
        "unexpected error: {err:?}"
    );
    let msg = err.to_string();
    assert!(msg.contains("configuration error"), "message: {msg}");
    assert!(msg.contains(ENV_CONFIG), "message: {msg}");

    guard.set(ENV_CONFIG, "");
    let empty_err = MidwayPaths::from_env().expect_err("empty MIDWAY_CONFIG_PATH must fail");
    assert!(matches!(
        empty_err,
        PathsError::MissingEnv { var } if var == ENV_CONFIG
    ));
}

#[test]
fn missing_socket() {
    let mut guard = EnvGuard::capture();
    guard.ensure_isolated_vars_except(Some(ENV_SOCKET));

    let err = MidwayPaths::from_env().expect_err("missing MIDWAY_SOCKET_PATH must fail");
    assert!(
        matches!(err, PathsError::MissingEnv { var } if var == ENV_SOCKET),
        "unexpected error: {err:?}"
    );
    let msg = err.to_string();
    assert!(msg.contains("configuration error"), "message: {msg}");
    assert!(msg.contains(ENV_SOCKET), "message: {msg}");

    guard.set(ENV_SOCKET, "");
    let empty_err = MidwayPaths::from_env().expect_err("empty MIDWAY_SOCKET_PATH must fail");
    assert!(matches!(
        empty_err,
        PathsError::MissingEnv { var } if var == ENV_SOCKET
    ));
}

#[test]
fn outside() {
    let parent_temp = TempDir::new().expect("create parent temp dir");
    let isolated_home = parent_temp.path().join("isolated-home");
    let sibling_outside = parent_temp.path().join("sibling-outside");
    fs::create_dir_all(&isolated_home).expect("create isolated home dir");
    fs::create_dir_all(&sibling_outside).expect("create sibling outside dir");

    let mut guard = EnvGuard::capture();
    guard.set(ENV_HOME, &isolated_home);
    guard.set(ENV_CONFIG, isolated_home.join("config.toml"));
    guard.set(ENV_SOCKET, isolated_home.join("midway.sock"));
    guard.set(ENV_DISABLE_RUNTIME, "1");

    let paths = MidwayPaths::from_env().expect("load isolated TempDir paths");

    let valid_target = isolated_home.join("state/nested/data.json");
    let verified_target = paths
        .ensure_isolated_write_target(&valid_target)
        .expect("target inside isolated root must be accepted");
    assert!(verified_target.ends_with(Path::new("state/nested/data.json")));

    let verified_config = paths
        .ensure_isolated_config_path()
        .expect("config inside isolated root must be accepted");
    assert!(verified_config.ends_with(Path::new("config.toml")));

    if let Some(parent) = verified_target.parent() {
        fs::create_dir_all(parent).expect("create nested dir inside isolated root");
    }
    fs::write(&verified_target, b"{}").expect("write inside isolated root");

    let sibling_target = sibling_outside.join("escape.txt");
    let sibling_err = paths
        .ensure_isolated_write_target(&sibling_target)
        .expect_err("sibling path outside isolated root must be rejected");
    assert!(matches!(
        sibling_err,
        PathsError::OutsideIsolationRoot { .. }
    ));

    let traversal_target = isolated_home.join("state/../../sibling-outside/escape.txt");
    let traversal_err = paths
        .ensure_isolated_write_target(&traversal_target)
        .expect_err("parent traversal escaping isolated root must be rejected");
    assert!(matches!(
        traversal_err,
        PathsError::OutsideIsolationRoot { .. }
    ));

    let relative_err = paths
        .ensure_isolated_write_target(Path::new("relative_escape.txt"))
        .expect_err("relative write target must be rejected");
    assert!(matches!(
        relative_err,
        PathsError::OutsideIsolationRoot { .. }
    ));

    let dot_err = paths
        .ensure_isolated_write_target(Path::new("."))
        .expect_err("relative '.' target must be rejected");
    assert!(matches!(dot_err, PathsError::OutsideIsolationRoot { .. }));

    let root_self_err = paths
        .ensure_isolated_write_target(&paths.home)
        .expect_err("isolation root itself must be rejected as non-strict descendant");
    assert!(matches!(
        root_self_err,
        PathsError::OutsideIsolationRoot { .. }
    ));

    let root_dot_err = paths
        .ensure_isolated_write_target(&paths.home.join("."))
        .expect_err("isolation root '/.' equivalence must be rejected");
    assert!(matches!(
        root_dot_err,
        PathsError::OutsideIsolationRoot { .. }
    ));

    let root_parent_fold_err = paths
        .ensure_isolated_write_target(&paths.home.join("state/.."))
        .expect_err("parent traversal folding back to isolation root must be rejected");
    assert!(matches!(
        root_parent_fold_err,
        PathsError::OutsideIsolationRoot { .. }
    ));

    let home_config_paths = MidwayPaths {
        home: isolated_home.clone(),
        config_path: isolated_home.clone(),
        socket_path: isolated_home.join("midway.sock"),
        disable_host_runtime: true,
    };
    let config_root_err = home_config_paths
        .ensure_isolated_config_path()
        .expect_err("config equal to isolation root itself must be rejected");
    assert!(matches!(
        config_root_err,
        PathsError::OutsideIsolationRoot { .. }
    ));

    let outside_config_paths = MidwayPaths {
        home: isolated_home.clone(),
        config_path: sibling_outside.join("config.toml"),
        socket_path: isolated_home.join("midway.sock"),
        disable_host_runtime: true,
    };
    let config_outside_err = outside_config_paths
        .ensure_isolated_config_path()
        .expect_err("config outside isolated root must be rejected");
    assert!(matches!(
        config_outside_err,
        PathsError::OutsideIsolationRoot { .. }
    ));

    #[cfg(unix)]
    {
        let nested_outside = sibling_outside.join("nested");
        fs::create_dir_all(&nested_outside).expect("create nested sibling outside dir");
        let link_path = isolated_home.join("escape_link");
        std::os::unix::fs::symlink(&nested_outside, &link_path)
            .expect("create unix symlink pointing outside root");
        let symlink_err = paths
            .ensure_isolated_write_target(&link_path.join("secret.txt"))
            .expect_err("symlink escaping isolated root must be rejected");
        assert!(matches!(
            symlink_err,
            PathsError::OutsideIsolationRoot { .. }
        ));

        let symlink_dotdot_err = paths
            .ensure_isolated_write_target(&link_path.join("../secret.txt"))
            .expect_err("symlink + .. resolving outside isolated root must be rejected");
        assert!(matches!(
            symlink_dotdot_err,
            PathsError::OutsideIsolationRoot { .. }
        ));
    }

    let outside_entries: Vec<_> = fs::read_dir(&sibling_outside)
        .expect("read sibling outside dir")
        .collect();
    #[cfg(unix)]
    assert_eq!(
        outside_entries.len(),
        1,
        "only pre-created nested test fixture directory may exist in sibling_outside"
    );
    #[cfg(not(unix))]
    assert!(
        outside_entries.is_empty(),
        "zero files must be created outside the isolated root"
    );

    let parent_entries: Vec<_> = fs::read_dir(parent_temp.path())
        .expect("read parent temp dir")
        .map(|entry| entry.expect("dir entry").file_name())
        .collect();
    assert_eq!(parent_entries.len(), 2);
}

#[test]
fn disabled() {
    let mut guard = EnvGuard::capture();
    guard.ensure_isolated_vars_except(None);
    guard.set(ENV_DISABLE_RUNTIME, "1");

    let paths = MidwayPaths::from_env().expect("load isolated paths");
    assert!(paths.disable_host_runtime);
    let err = paths
        .ensure_host_runtime_allowed()
        .expect_err("host runtime must be rejected when MIDWAY_DISABLE_HOST_RUNTIME=1");
    assert!(matches!(err, PathsError::HostRuntimeDisabled));
    assert!(err.to_string().contains(ENV_DISABLE_RUNTIME));

    guard.set(ENV_DISABLE_RUNTIME, "true");
    let true_paths = MidwayPaths::from_env().expect("load isolated paths with true");
    assert!(true_paths.disable_host_runtime);
    assert!(matches!(
        true_paths.ensure_host_runtime_allowed(),
        Err(PathsError::HostRuntimeDisabled)
    ));

    guard.set(ENV_DISABLE_RUNTIME, "0");
    let enabled_paths = MidwayPaths::from_env().expect("load isolated paths with 0");
    assert!(!enabled_paths.disable_host_runtime);
    assert!(enabled_paths.ensure_host_runtime_allowed().is_ok());
}
