//! Versioned state for the current user's control plane.

use serde::{Deserialize, Serialize};

use crate::{ErrorCode, MidwayError};

pub const STATE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "StateInput")]
pub struct MidwayState {
    pub schema_version: u32,
    /// Names of the user's control-plane profiles.
    pub profiles: Vec<String>,
}

impl Default for MidwayState {
    fn default() -> Self {
        Self::new()
    }
}

// As with config, accept only named fields, never positional arrays.
#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum StateInput {
    Object {
        schema_version: u32,
        #[serde(default)]
        profiles: Vec<String>,
    },
}

impl TryFrom<StateInput> for MidwayState {
    type Error = StateError;

    fn try_from(input: StateInput) -> Result<Self, Self::Error> {
        let StateInput::Object {
            schema_version,
            profiles,
        } = input;
        if schema_version != STATE_SCHEMA_VERSION {
            return Err(StateError::UnsupportedVersion);
        }
        Ok(Self {
            schema_version,
            profiles,
        })
    }
}

impl MidwayState {
    pub fn new() -> Self {
        Self {
            schema_version: STATE_SCHEMA_VERSION,
            profiles: Vec::new(),
        }
    }

    pub fn from_json_str(input: &str) -> Result<Self, StateError> {
        let fields: StateInput =
            serde_json::from_str(input).map_err(|_| StateError::InvalidDocument)?;
        fields.try_into()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StateError {
    #[error("Invalid control-plane state")]
    InvalidDocument,
    #[error("Unsupported state schema version")]
    UnsupportedVersion,
}

impl From<StateError> for MidwayError {
    fn from(error: StateError) -> Self {
        Self::new(ErrorCode::InvalidConfig, error.to_string())
    }
}
