use std::ffi::OsString;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use midway_core::config::{load_toml, parse_toml};
use midway_core::paths::ConfigPlatform;
use midway_core::{ConfigError, MidwayConfig, MidwayError, MidwayPaths, PathsError};
use tempfile::{TempDir, tempdir};

#[test]
fn explicit() {
    let temp = tempdir().unwrap();
    let chosen = temp.path().join("chosen.toml");
    let supplied = temp.path().join("argument.toml");
    let mut reads = Vec::new();
    let mut lookup = |key| {
        reads.push(key);
        Some(chosen.clone().into_os_string())
    };
    assert_eq!(
        MidwayPaths::config_path_for_platform(ConfigPlatform::MacOs, Some(&supplied), &mut lookup)
            .unwrap(),
        supplied
    );
    assert_eq!(MidwayPaths::config_path(Some(&supplied)).unwrap(), supplied);
    assert!(matches!(
        MidwayPaths::config_path_for_platform(
            ConfigPlatform::MacOs,
            Some(Path::new("")),
            &mut lookup
        ),
        Err(PathsError::InvalidPath { .. })
    ));
    assert_eq!(
        MidwayPaths::config_path_for_platform(ConfigPlatform::MacOs, None, lookup).unwrap(),
        chosen
    );
    assert_eq!(reads, ["MIDWAY_CONFIG_PATH"]);
    for empty in ["", " \t"] {
        assert!(matches!(
            MidwayPaths::config_path_for_platform(ConfigPlatform::Linux, None, |_| Some(
                empty.into()
            )),
            Err(PathsError::MissingEnv {
                var: "MIDWAY_CONFIG_PATH"
            })
        ));
    }
}

fn assert_default_paths(
    platform: ConfigPlatform,
    lookup: impl Fn(&'static str) -> Option<OsString>,
    expected_root: PathBuf,
) {
    assert_eq!(
        MidwayPaths::config_root_for_platform(platform, &lookup).unwrap(),
        expected_root
    );
    assert_eq!(
        MidwayPaths::config_path_for_platform(platform, None, lookup).unwrap(),
        expected_root.join("config.toml")
    );
    assert!(!expected_root.exists());
}

#[test]
fn mac_path() {
    let temp = tempdir().unwrap();
    let home = temp.path().join("home");
    assert_default_paths(
        ConfigPlatform::MacOs,
        |key| (key == "HOME").then(|| home.clone().into_os_string()),
        home.join("Library")
            .join("Application Support")
            .join("midway"),
    );
    assert!(matches!(
        MidwayPaths::config_root_for_platform(ConfigPlatform::MacOs, |_| None),
        Err(PathsError::MissingEnv { var: "HOME" })
    ));
}

#[test]
fn linux_path() {
    let temp = tempdir().unwrap();
    let home = temp.path().join("home");
    let xdg = temp.path().join("xdg");
    assert_default_paths(
        ConfigPlatform::Linux,
        |key| match key {
            "XDG_CONFIG_HOME" => Some(xdg.clone().into_os_string()),
            "HOME" => Some(home.clone().into_os_string()),
            _ => None,
        },
        xdg.join("midway"),
    );
    assert_default_paths(
        ConfigPlatform::Linux,
        |key| (key == "HOME").then(|| home.clone().into_os_string()),
        home.join(".config").join("midway"),
    );
    assert!(matches!(
        MidwayPaths::config_root_for_platform(ConfigPlatform::Linux, |key| {
            if key == "XDG_CONFIG_HOME" {
                Some(" ".into())
            } else {
                Some(home.clone().into_os_string())
            }
        }),
        Err(PathsError::MissingEnv {
            var: "XDG_CONFIG_HOME"
        })
    ));
}

#[test]
fn windows_path() {
    let temp = tempdir().unwrap();
    let appdata = temp.path().join("appdata");
    assert_default_paths(
        ConfigPlatform::Windows,
        |key| (key == "APPDATA").then(|| appdata.clone().into_os_string()),
        appdata.join("midway"),
    );
    assert!(matches!(
        MidwayPaths::config_root_for_platform(ConfigPlatform::Windows, |key| (key == "HOME")
            .then(|| appdata.clone().into_os_string())),
        Err(PathsError::MissingEnv { var: "APPDATA" })
    ));
}

fn write_config(contents: &[u8]) -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let file = dir.path().join("private-marker.toml");
    fs::write(&file, contents).unwrap();
    #[cfg(unix)]
    {
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    }
    (dir, file)
}

fn assert_public_code(error: ConfigError, code: &str) {
    let public = MidwayError::from(error);
    assert_eq!(public.details().code, code);
    assert!(!public.to_string().contains("private-marker"));
}

#[test]
fn unsafe_perms() {
    #[cfg(unix)]
    unsafe_perms_on_unix();
}

#[cfg(unix)]
fn unsafe_perms_on_unix() {
    fn assert_unsafe(path: &Path) {
        let error = load_toml(path).unwrap_err();
        assert!(matches!(error, ConfigError::UnsafeConfigPath));
        assert_public_code(error, "MW-CFG-002");
    }

    let (_dir, file) = write_config(b"");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    assert_unsafe(&file);

    let (dir, file) = write_config(b"");
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o777)).unwrap();
    assert_unsafe(&file);

    let (dir, file) = write_config(b"");
    let link = dir.path().join("linked.toml");
    symlink(&file, &link).unwrap();
    assert_unsafe(&link);

    let (dir, file) = write_config(b"");
    let link = dir.path().join("linked-dir");
    symlink(dir.path(), &link).unwrap();
    assert_unsafe(&link.join(file.file_name().unwrap()));

    let (dir, _) = write_config(b"");
    let leaf = dir.path().join("config.toml");
    fs::create_dir(&leaf).unwrap();
    fs::set_permissions(&leaf, fs::Permissions::from_mode(0o700)).unwrap();
    assert_unsafe(&leaf);
}

#[test]
fn parse() {
    for empty in ["", " \t\n", "# comment only\n"] {
        assert_eq!(parse_toml(empty).unwrap(), MidwayConfig::default());
        assert_eq!(
            toml::from_str::<MidwayConfig>(empty).unwrap(),
            MidwayConfig::default()
        );
    }
    let config = MidwayConfig {
        disable_host_runtime: false,
        ..MidwayConfig::default()
    };
    let document = toml::to_string(&config).unwrap();
    let (_dir, file) = write_config(document.as_bytes());
    assert_eq!(toml::from_str::<MidwayConfig>(&document).unwrap(), config);
    assert_eq!(parse_toml(&document).unwrap(), config);
    assert_eq!(load_toml(&file).unwrap(), config);
}

#[test]
fn invalid() {
    for document in [
        "this = [",
        "private-marker = true",
        "disable_host_runtime = 1",
        "schema_version = '1'",
        "schema_version = 1\nschema_version = 1",
    ] {
        let (_dir, path) = write_config(document.as_bytes());
        for error in [
            parse_toml(document).unwrap_err(),
            load_toml(&path).unwrap_err(),
        ] {
            assert!(matches!(error, ConfigError::InvalidDocument));
            assert_public_code(error, "MW-CFG-001");
        }
    }
    for version in [0, 2, 99] {
        let error = parse_toml(&format!("schema_version = {version}")).unwrap_err();
        assert!(matches!(error, ConfigError::UnsupportedVersion));
        assert_public_code(error, "MW-CFG-001");
    }
    let (_dir, file) = write_config(&[0xff]);
    assert_public_code(load_toml(&file).unwrap_err(), "MW-CFG-001");
    fs::remove_file(&file).unwrap();
    assert_public_code(load_toml(&file).unwrap_err(), "MW-CFG-001");
}
