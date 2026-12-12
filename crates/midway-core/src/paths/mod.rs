//! Isolated path resolution and host-runtime boundary guards (GC-13).

use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Component, Path, PathBuf};

const ENV_MIDWAY_HOME: &str = "MIDWAY_HOME";
const ENV_MIDWAY_CONFIG_PATH: &str = "MIDWAY_CONFIG_PATH";
const ENV_MIDWAY_SOCKET_PATH: &str = "MIDWAY_SOCKET_PATH";
const ENV_MIDWAY_DISABLE_HOST_RUNTIME: &str = "MIDWAY_DISABLE_HOST_RUNTIME";
const ENV_HOME: &str = "HOME";
const ENV_XDG_CONFIG_HOME: &str = "XDG_CONFIG_HOME";
const ENV_APPDATA: &str = "APPDATA";

/// Platforms with a defined per-user configuration directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigPlatform {
    MacOs,
    Linux,
    Windows,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ConfigPathSafetyError {
    #[error("unsafe configuration path `{}`: {reason}", path.display())]
    Unsafe { path: PathBuf, reason: &'static str },
    #[error("could not inspect configuration path `{}`: {source}", path.display())]
    Inspect {
        path: PathBuf,
        source: std::io::Error,
    },
}

/// Structured configuration and isolation boundary errors for [`MidwayPaths`].
#[derive(Debug, thiserror::Error)]
pub enum PathsError {
    /// A required isolation environment variable is unset or empty.
    #[error(
        "configuration error: required isolation environment variable `{var}` is missing or empty"
    )]
    MissingEnv {
        /// Environment variable name.
        var: &'static str,
    },

    /// An isolation environment variable contains an unrecognized value.
    #[error("configuration error: invalid value `{value}` for environment variable `{var}`")]
    InvalidEnvValue {
        /// Environment variable name.
        var: &'static str,
        /// Invalid raw string value.
        value: String,
    },

    /// A configured path failed structural validation.
    #[error("configuration error: invalid path `{}`: {reason}", path.display())]
    InvalidPath {
        /// Offending path.
        path: PathBuf,
        /// Validation failure reason.
        reason: &'static str,
    },

    /// A target write path escapes the configured `MIDWAY_HOME` isolation root.
    #[error(
        "isolation error: target path `{}` is outside isolated MIDWAY_HOME `{}`",
        target.display(),
        home.display()
    )]
    OutsideIsolationRoot {
        /// Attempted write path.
        target: PathBuf,
        /// Configured isolation root.
        home: PathBuf,
    },

    /// Host runtime access was requested while `MIDWAY_DISABLE_HOST_RUNTIME` is active.
    #[error("isolation error: host runtime access is disabled by MIDWAY_DISABLE_HOST_RUNTIME")]
    HostRuntimeDisabled,

    /// Filesystem metadata or canonicalization failed while checking path isolation.
    #[error("isolation error: failed to inspect path `{}`: {source}", path.display())]
    Io {
        /// Path being inspected.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },
}

/// Resolved isolation paths and runtime policy for Midway processes and tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MidwayPaths {
    /// Isolated Midway state root (`MIDWAY_HOME`).
    pub home: PathBuf,
    /// Isolated configuration file path (`MIDWAY_CONFIG_PATH`).
    pub config_path: PathBuf,
    /// Isolated local IPC endpoint (`MIDWAY_SOCKET_PATH`).
    pub socket_path: PathBuf,
    /// Whether host runtime access is blocked (`MIDWAY_DISABLE_HOST_RUNTIME`).
    pub disable_host_runtime: bool,
}

impl MidwayPaths {
    /// Selects an explicit file, the environment override, or the native user default.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub fn config_path(explicit: Option<&Path>) -> Result<PathBuf, PathsError> {
        let platform = if cfg!(target_os = "macos") {
            ConfigPlatform::MacOs
        } else if cfg!(windows) {
            ConfigPlatform::Windows
        } else {
            ConfigPlatform::Linux
        };
        Self::config_path_for_platform(platform, explicit, std::env::var_os)
    }

    /// Resolves the config filename without accessing the filesystem.
    pub fn config_path_for_platform<F>(
        platform: ConfigPlatform,
        explicit: Option<&Path>,
        mut lookup: F,
    ) -> Result<PathBuf, PathsError>
    where
        F: FnMut(&'static str) -> Option<OsString>,
    {
        if let Some(path) = explicit {
            if path.as_os_str().is_empty() {
                return Err(PathsError::InvalidPath {
                    path: path.to_owned(),
                    reason: "explicit config path must not be empty",
                });
            }
            return Ok(path.to_owned());
        }
        if let Some(value) = lookup(ENV_MIDWAY_CONFIG_PATH) {
            return Ok(non_empty_env(Some(value), ENV_MIDWAY_CONFIG_PATH)?.into());
        }
        Ok(Self::config_root_for_platform(platform, lookup)?.join("config.toml"))
    }

    /// Resolves the per-user Midway directory, independently of file overrides.
    pub fn config_root_for_platform<F>(
        platform: ConfigPlatform,
        mut lookup: F,
    ) -> Result<PathBuf, PathsError>
    where
        F: FnMut(&'static str) -> Option<OsString>,
    {
        let base = match platform {
            ConfigPlatform::MacOs => PathBuf::from(non_empty_env(lookup(ENV_HOME), ENV_HOME)?)
                .join("Library")
                .join("Application Support"),
            ConfigPlatform::Linux => match lookup(ENV_XDG_CONFIG_HOME) {
                Some(value) => PathBuf::from(non_empty_env(Some(value), ENV_XDG_CONFIG_HOME)?),
                None => PathBuf::from(non_empty_env(lookup(ENV_HOME), ENV_HOME)?).join(".config"),
            },
            ConfigPlatform::Windows => {
                PathBuf::from(non_empty_env(lookup(ENV_APPDATA), ENV_APPDATA)?)
            }
        };
        Ok(base.join("midway"))
    }

    /// Loads [`MidwayPaths`] from process environment variables.
    ///
    /// Requires `MIDWAY_HOME`, `MIDWAY_CONFIG_PATH`, and `MIDWAY_SOCKET_PATH`
    /// to be set and non-empty so tests never fall back to `~/.midway` or
    /// host runtime endpoints.
    pub fn from_env() -> Result<Self, PathsError> {
        Self::from_lookup(std::env::var_os)
    }

    /// Loads [`MidwayPaths`] from a custom environment variable lookup function.
    pub fn from_lookup<F>(mut lookup: F) -> Result<Self, PathsError>
    where
        F: FnMut(&'static str) -> Option<OsString>,
    {
        let home = PathBuf::from(non_empty_env(lookup(ENV_MIDWAY_HOME), ENV_MIDWAY_HOME)?);
        let config_path = PathBuf::from(non_empty_env(
            lookup(ENV_MIDWAY_CONFIG_PATH),
            ENV_MIDWAY_CONFIG_PATH,
        )?);
        let socket_path = PathBuf::from(non_empty_env(
            lookup(ENV_MIDWAY_SOCKET_PATH),
            ENV_MIDWAY_SOCKET_PATH,
        )?);
        let disable_host_runtime = parse_bool_env(
            lookup(ENV_MIDWAY_DISABLE_HOST_RUNTIME),
            ENV_MIDWAY_DISABLE_HOST_RUNTIME,
        )?;

        Ok(Self {
            home,
            config_path,
            socket_path,
            disable_host_runtime,
        })
    }

    /// Builds a per-case Windows named-pipe endpoint (`\\.\pipe\midway-test-<unique_id>`).
    pub fn unique_windows_pipe_name(unique_id: &str) -> Result<String, PathsError> {
        let trimmed = unique_id.trim();
        if trimmed.is_empty() {
            return Err(PathsError::InvalidPath {
                path: PathBuf::from(unique_id),
                reason: "unique test id must not be empty",
            });
        }
        if trimmed != unique_id {
            return Err(PathsError::InvalidPath {
                path: PathBuf::from(unique_id),
                reason: "unique test id must not have leading or trailing whitespace",
            });
        }
        if unique_id.contains(['\\', '/', '\0']) {
            return Err(PathsError::InvalidPath {
                path: PathBuf::from(unique_id),
                reason: "unique test id must not contain path separators or NUL",
            });
        }
        Ok(format!(r"\\.\pipe\midway-test-{unique_id}"))
    }

    /// Builds an isolated [`MidwayPaths`] rooted at `root` with host runtime disabled.
    ///
    /// Uses `\\.\pipe\midway-test-<unique_id>` on Windows and `root.join("midway.sock")`
    /// on non-Windows platforms.
    pub fn isolated_for_test(root: &Path, unique_id: &str) -> Result<Self, PathsError> {
        if !root.is_absolute() {
            return Err(PathsError::InvalidPath {
                path: root.to_path_buf(),
                reason: "isolation root must be an absolute path",
            });
        }

        let windows_pipe = Self::unique_windows_pipe_name(unique_id)?;
        let socket_path = if cfg!(windows) {
            PathBuf::from(windows_pipe)
        } else {
            root.join("midway.sock")
        };

        Ok(Self {
            home: root.to_path_buf(),
            config_path: root.join("config.toml"),
            socket_path,
            disable_host_runtime: true,
        })
    }

    /// Verifies that `target` resolves strictly inside `self.home`.
    ///
    /// Resolves symlinks for all existing path prefixes and folds `.` / `..`
    /// without requiring the target leaf or its non-existent parent directories
    /// to already exist on disk.
    pub fn ensure_isolated_write_target(&self, target: &Path) -> Result<PathBuf, PathsError> {
        if !self.home.is_absolute() {
            return Err(PathsError::InvalidPath {
                path: self.home.clone(),
                reason: "MIDWAY_HOME must be an absolute path",
            });
        }
        if !target.is_absolute() {
            return Err(PathsError::OutsideIsolationRoot {
                target: target.to_path_buf(),
                home: self.home.clone(),
            });
        }

        let resolved_home = resolve_path_preserving_missing(&self.home)?;
        let resolved_target = resolve_path_preserving_missing(target)?;

        if resolved_target == resolved_home || !resolved_target.starts_with(&resolved_home) {
            return Err(PathsError::OutsideIsolationRoot {
                target: target.to_path_buf(),
                home: self.home.clone(),
            });
        }

        Ok(resolved_target)
    }

    /// Verifies that `self.config_path` resides strictly inside `self.home`.
    pub fn ensure_isolated_config_path(&self) -> Result<PathBuf, PathsError> {
        self.ensure_isolated_write_target(&self.config_path)
    }

    /// Rejects host runtime access when `MIDWAY_DISABLE_HOST_RUNTIME` is enabled.
    pub fn ensure_host_runtime_allowed(&self) -> Result<(), PathsError> {
        if self.disable_host_runtime {
            return Err(PathsError::HostRuntimeDisabled);
        }
        Ok(())
    }
}

pub(crate) fn ensure_safe_config_file(path: &Path) -> Result<(), ConfigPathSafetyError> {
    let parent = match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };
    ensure_safe_config_dir(parent)?;
    if !config_metadata(path)?.is_file() {
        return Err(ConfigPathSafetyError::Unsafe {
            path: path.to_owned(),
            reason: "expected a regular file",
        });
    }
    Ok(())
}

pub(crate) fn ensure_safe_config_dir(path: &Path) -> Result<(), ConfigPathSafetyError> {
    if !config_metadata(path)?.is_dir() {
        return Err(ConfigPathSafetyError::Unsafe {
            path: path.to_owned(),
            reason: "expected a directory",
        });
    }
    Ok(())
}

fn config_metadata(path: &Path) -> Result<fs::Metadata, ConfigPathSafetyError> {
    let metadata = fs::symlink_metadata(path).map_err(|source| ConfigPathSafetyError::Inspect {
        path: path.to_owned(),
        source,
    })?;
    if metadata.file_type().is_symlink() {
        return Err(ConfigPathSafetyError::Unsafe {
            path: path.to_owned(),
            reason: "symbolic link",
        });
    }
    #[cfg(unix)]
    if metadata.permissions().mode() & 0o077 != 0 {
        return Err(ConfigPathSafetyError::Unsafe {
            path: path.to_owned(),
            reason: "group or other permission bits are set",
        });
    }
    Ok(metadata)
}

fn non_empty_env(raw: Option<OsString>, var: &'static str) -> Result<OsString, PathsError> {
    let Some(value) = raw else {
        return Err(PathsError::MissingEnv { var });
    };
    if value.is_empty() || value.to_str().is_some_and(|s| s.trim().is_empty()) {
        return Err(PathsError::MissingEnv { var });
    }
    Ok(value)
}

fn parse_bool_env(raw: Option<OsString>, var: &'static str) -> Result<bool, PathsError> {
    let Some(value) = raw else {
        return Ok(false);
    };
    let Some(text) = value.to_str() else {
        return Err(PathsError::InvalidEnvValue {
            var,
            value: value.to_string_lossy().into_owned(),
        });
    };
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(false);
    }
    if trimmed == "1" || trimmed.eq_ignore_ascii_case("true") {
        return Ok(true);
    }
    if trimmed == "0" || trimmed.eq_ignore_ascii_case("false") {
        return Ok(false);
    }
    Err(PathsError::InvalidEnvValue {
        var,
        value: text.to_owned(),
    })
}

fn resolve_path_preserving_missing(path: &Path) -> Result<PathBuf, PathsError> {
    let mut resolved = PathBuf::new();

    for component in path.components() {
        match component {
            Component::Prefix(prefix) => {
                resolved.push(prefix.as_os_str());
            }
            Component::RootDir => {
                resolved.push(Component::RootDir.as_os_str());
                resolved = canonicalize_if_exists(resolved)?;
            }
            Component::CurDir => {}
            Component::ParentDir => {
                resolved = canonicalize_if_exists(resolved)?;
                let _ = resolved.pop();
            }
            Component::Normal(segment) => {
                resolved.push(segment);
                resolved = canonicalize_if_exists(resolved)?;
            }
        }
    }

    Ok(resolved)
}

fn canonicalize_if_exists(path: PathBuf) -> Result<PathBuf, PathsError> {
    match std::fs::symlink_metadata(&path) {
        Ok(meta) => match std::fs::canonicalize(&path) {
            Ok(canonical) => Ok(canonical),
            Err(err) if meta.file_type().is_symlink() && err.kind() == ErrorKind::NotFound => {
                Err(PathsError::InvalidPath {
                    path,
                    reason: "dangling symlink in isolation path check",
                })
            }
            Err(err) => Err(PathsError::Io { path, source: err }),
        },
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(path),
        Err(err) => Err(PathsError::Io { path, source: err }),
    }
}
