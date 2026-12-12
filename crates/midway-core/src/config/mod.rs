//! Versioned preferences for the current user's control plane.

pub mod toml;
pub use toml::{load_toml, parse_toml};

use serde::{Deserialize, Serialize};

use crate::{ErrorCode, MidwayError};

pub const CONFIG_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "ConfigInput")]
pub struct MidwayConfig {
    pub schema_version: u32,
    pub disable_host_runtime: bool,
}

impl Default for MidwayConfig {
    fn default() -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_VERSION,
            disable_host_runtime: true,
        }
    }
}

// An untagged struct variant accepts a named object only. A plain Serde
// struct also accepts positional arrays, which are outside the JSON schema.
#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum ConfigInput {
    Object {
        #[serde(default = "default_schema_version")]
        schema_version: u32,
        #[serde(default = "default_disable_host_runtime")]
        disable_host_runtime: bool,
    },
}

fn default_schema_version() -> u32 {
    CONFIG_SCHEMA_VERSION
}

fn default_disable_host_runtime() -> bool {
    MidwayConfig::default().disable_host_runtime
}

impl TryFrom<ConfigInput> for MidwayConfig {
    type Error = ConfigError;

    fn try_from(input: ConfigInput) -> Result<Self, Self::Error> {
        let ConfigInput::Object {
            schema_version,
            disable_host_runtime,
        } = input;
        if schema_version != CONFIG_SCHEMA_VERSION {
            return Err(ConfigError::UnsupportedVersion);
        }
        Ok(Self {
            schema_version,
            disable_host_runtime,
        })
    }
}

impl MidwayConfig {
    pub fn from_json_str(input: &str) -> Result<Self, ConfigError> {
        if input.trim().is_empty() {
            return Ok(Self::default());
        }
        let fields: ConfigInput =
            serde_json::from_str(input).map_err(|_| ConfigError::InvalidDocument)?;
        fields.try_into()
    }

    pub fn to_json_string(&self) -> Result<String, ConfigError> {
        if self.schema_version != CONFIG_SCHEMA_VERSION {
            return Err(ConfigError::UnsupportedVersion);
        }
        serde_json::to_string(self).map_err(|_| ConfigError::InvalidDocument)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Invalid control-plane configuration")]
    InvalidDocument,
    #[error("Unsupported configuration schema version")]
    UnsupportedVersion,
    #[error("Unsafe configuration file or directory")]
    UnsafeConfigPath,
}

impl From<ConfigError> for MidwayError {
    fn from(error: ConfigError) -> Self {
        let code = match error {
            ConfigError::InvalidDocument | ConfigError::UnsupportedVersion => {
                ErrorCode::InvalidConfig
            }
            ConfigError::UnsafeConfigPath => ErrorCode::UnsafeConfigPath,
        };
        Self::new(code, error.to_string())
    }
}
