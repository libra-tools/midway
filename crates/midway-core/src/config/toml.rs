//! TOML input for the versioned control-plane configuration.

use std::fs;
use std::path::Path;

use super::{ConfigError, ConfigInput, MidwayConfig};
use crate::paths::{ConfigPathSafetyError, ensure_safe_config_file};

/// Parses a TOML table using the same defaults and version check as JSON.
pub fn parse_toml(input: &str) -> Result<MidwayConfig, ConfigError> {
    let fields: ConfigInput = ::toml::from_str(input).map_err(|_| ConfigError::InvalidDocument)?;
    fields.try_into()
}

/// Checks the file and its immediate directory before reading its UTF-8 contents.
pub fn load_toml(path: &Path) -> Result<MidwayConfig, ConfigError> {
    ensure_safe_config_file(path)?;
    let input = fs::read_to_string(path).map_err(|_| ConfigError::InvalidDocument)?;
    parse_toml(&input)
}

impl From<ConfigPathSafetyError> for ConfigError {
    fn from(error: ConfigPathSafetyError) -> Self {
        match error {
            ConfigPathSafetyError::Unsafe { .. } => Self::UnsafeConfigPath,
            ConfigPathSafetyError::Inspect { .. } => Self::InvalidDocument,
        }
    }
}
