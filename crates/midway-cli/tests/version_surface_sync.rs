//! Workspace version synchronization and CLI version surface checks (FB-02).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use midway_core::MidwayPaths;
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

fn read_toml(path: &Path) -> TomlValue {
    let raw = fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
    raw.parse::<TomlValue>()
        .unwrap_or_else(|err| panic!("failed to parse {}: {err}", path.display()))
}

fn root_workspace_version() -> String {
    let manifest = read_toml(&workspace_root().join("Cargo.toml"));
    manifest
        .get("workspace")
        .and_then(|ws| ws.get("package"))
        .and_then(|pkg| pkg.get("version"))
        .and_then(TomlValue::as_str)
        .expect("[workspace.package].version must be a string in root Cargo.toml")
        .to_owned()
}

fn is_strict_semver(version: &str) -> bool {
    let mut parts = version.split('.');
    let Some(major) = parts.next() else {
        return false;
    };
    let Some(minor) = parts.next() else {
        return false;
    };
    let Some(patch) = parts.next() else {
        return false;
    };
    if parts.next().is_some() {
        return false;
    }
    [major, minor, patch]
        .into_iter()
        .all(|segment| !segment.is_empty() && segment.bytes().all(|b| b.is_ascii_digit()))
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
fn bootstrap_pin() {
    let root_version = root_workspace_version();
    assert!(
        is_strict_semver(&root_version),
        "workspace version must be strict X.Y.Z semver, got {root_version:?}"
    );
    assert_eq!(
        root_version,
        env!("CARGO_PKG_VERSION"),
        "compiled midway CARGO_PKG_VERSION must match root workspace version"
    );

    if let Ok(expected) = std::env::var("MIDWAY_BOOTSTRAP_EXPECT") {
        assert_eq!(
            root_version, expected,
            "root version must match MIDWAY_BOOTSTRAP_EXPECT"
        );
    }

    if let Ok(ref_name) = std::env::var("GITHUB_REF_NAME")
        && let Some(tag_version) = ref_name.strip_prefix('v')
    {
        assert_eq!(
            root_version, tag_version,
            "root version must match GITHUB_REF_NAME tag {ref_name}"
        );
    }
}

#[test]
fn inherits() {
    let root_dir = workspace_root();
    let root_manifest = read_toml(&root_dir.join("Cargo.toml"));
    let root_version = root_workspace_version();

    let members = root_manifest
        .get("workspace")
        .and_then(|ws| ws.get("members"))
        .and_then(TomlValue::as_array)
        .expect("[workspace].members must be an array in root Cargo.toml");
    assert!(!members.is_empty(), "[workspace].members must not be empty");

    let mut member_names = BTreeSet::new();
    for member_val in members {
        let member_rel = member_val
            .as_str()
            .expect("each [workspace].members entry must be a string");
        let member_manifest = read_toml(&root_dir.join(member_rel).join("Cargo.toml"));
        let package = member_manifest
            .get("package")
            .and_then(TomlValue::as_table)
            .unwrap_or_else(|| panic!("{member_rel}/Cargo.toml must have [package]"));
        let pkg_name = package
            .get("name")
            .and_then(TomlValue::as_str)
            .unwrap_or_else(|| panic!("{member_rel}/Cargo.toml [package].name must be a string"));
        let inherits_version = package
            .get("version")
            .and_then(TomlValue::as_table)
            .and_then(|ver| ver.get("workspace"))
            .and_then(TomlValue::as_bool);
        assert_eq!(
            inherits_version,
            Some(true),
            "{member_rel}/Cargo.toml must declare version.workspace = true"
        );
        member_names.insert(pkg_name.to_owned());
    }
    assert!(
        member_names.contains("midway"),
        "workspace members must include `midway`, found {member_names:?}"
    );
    assert!(
        member_names.contains("midway-core"),
        "workspace members must include `midway-core`, found {member_names:?}"
    );

    let cargo_bin = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo_bin)
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .arg("--manifest-path")
        .arg(root_dir.join("Cargo.toml"))
        .output()
        .expect("execute cargo metadata");
    assert!(
        output.status.success(),
        "cargo metadata failed: status={:?}, stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );

    let metadata: JsonValue =
        serde_json::from_slice(&output.stdout).expect("parse cargo metadata JSON");
    let workspace_member_ids: BTreeSet<String> = metadata["workspace_members"]
        .as_array()
        .expect("cargo metadata workspace_members array")
        .iter()
        .map(|v| {
            v.as_str()
                .expect("workspace member ID must be string")
                .to_owned()
        })
        .collect();
    assert_eq!(workspace_member_ids.len(), member_names.len());

    let mut versions_by_name = BTreeMap::new();
    for pkg in metadata["packages"]
        .as_array()
        .expect("cargo metadata packages array")
    {
        let id = pkg["id"].as_str().expect("package id");
        if workspace_member_ids.contains(id) {
            let name = pkg["name"].as_str().expect("package name").to_owned();
            let version = pkg["version"].as_str().expect("package version").to_owned();
            assert_eq!(
                version, root_version,
                "workspace member `{name}` version {version} differs from root {root_version}"
            );
            if let Ok(ref_name) = std::env::var("GITHUB_REF_NAME")
                && let Some(tag_version) = ref_name.strip_prefix('v')
            {
                assert_eq!(
                    version, tag_version,
                    "workspace member `{name}` version differs from tag {ref_name}"
                );
            }
            versions_by_name.insert(name, version);
        }
    }
    assert_eq!(
        versions_by_name.keys().cloned().collect::<BTreeSet<_>>(),
        member_names
    );
}

#[test]
fn human() {
    let root_version = root_workspace_version();
    let expected = format!("midway {root_version}");

    let (output, temp) = run_isolated_cli(&["--version"], "version-human-flag");
    assert_eq!(
        output.status.code(),
        Some(0),
        "midway --version failed: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("midway --version stdout UTF-8");
    let stderr = String::from_utf8(output.stderr).expect("midway --version stderr UTF-8");
    assert_eq!(stdout.trim(), expected);
    assert!(stderr.is_empty(), "unexpected stderr: {stderr:?}");
    assert_eq!(
        fs::read_dir(temp.path()).expect("read temp dir").count(),
        0,
        "midway --version must not write files"
    );

    let (subcmd_output, subcmd_temp) = run_isolated_cli(&["version"], "version-human-subcmd");
    assert_eq!(subcmd_output.status.code(), Some(0));
    let subcmd_stdout =
        String::from_utf8(subcmd_output.stdout).expect("midway version stdout UTF-8");
    let subcmd_stderr =
        String::from_utf8(subcmd_output.stderr).expect("midway version stderr UTF-8");
    assert_eq!(subcmd_stdout.trim(), expected);
    assert!(
        subcmd_stderr.is_empty(),
        "unexpected stderr: {subcmd_stderr:?}"
    );
    assert_eq!(
        fs::read_dir(subcmd_temp.path())
            .expect("read temp dir")
            .count(),
        0,
        "midway version must not write files"
    );
}

#[test]
fn json() {
    let root_version = root_workspace_version();
    let (output, temp) = run_isolated_cli(&["version", "--json"], "version-json");
    assert_eq!(
        output.status.code(),
        Some(0),
        "midway version --json failed: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("midway version --json stdout UTF-8");
    let stderr = String::from_utf8(output.stderr).expect("midway version --json stderr UTF-8");
    assert!(stderr.is_empty(), "unexpected stderr: {stderr:?}");

    let payload: JsonValue =
        serde_json::from_str(stdout.trim()).expect("midway version --json must output valid JSON");
    assert_eq!(payload["schema_version"].as_str(), Some("1"));
    assert_eq!(payload["ok"].as_bool(), Some(true));
    assert_eq!(
        payload["data"]["version"].as_str(),
        Some(root_version.as_str())
    );
    assert!(payload.get("error").is_none());

    assert_eq!(
        fs::read_dir(temp.path()).expect("read temp dir").count(),
        0,
        "midway version --json must not write files"
    );
}
