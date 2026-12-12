use midway_core::{
    CONFIG_SCHEMA_VERSION, ConfigError, ErrorCode, MidwayConfig, MidwayError, MidwayState,
    STATE_SCHEMA_VERSION, StateError,
};

#[test]
fn defaults() -> Result<(), ConfigError> {
    let canonical = MidwayConfig::default();
    assert_eq!(canonical.schema_version, CONFIG_SCHEMA_VERSION);
    assert_eq!(CONFIG_SCHEMA_VERSION, 1);
    assert!(canonical.disable_host_runtime);
    for input in ["", " \t\n", "{}", r#"{"schema_version":1}"#] {
        assert_eq!(MidwayConfig::from_json_str(input)?, canonical);
    }
    Ok(())
}

#[test]
fn state() -> Result<(), StateError> {
    let new = MidwayState::new();
    assert_eq!(new.schema_version, STATE_SCHEMA_VERSION);
    assert_eq!(STATE_SCHEMA_VERSION, 1);
    assert!(new.profiles.is_empty());
    assert_eq!(MidwayState::from_json_str(r#"{"schema_version":1}"#)?, new);
    let loaded = MidwayState::from_json_str(r#"{"schema_version":1,"profiles":["local"]}"#)?;
    assert_eq!(loaded.profiles, ["local"]);
    Ok(())
}

fn assert_public_error(error: impl Into<MidwayError>) {
    let error = error.into();
    assert_eq!(error.details().code, ErrorCode::InvalidConfig.entry().code);
    assert_eq!(error.details().code, "MW-CFG-001");
    assert!(!error.to_string().contains("private-marker"));
}

#[test]
fn future() {
    for version in [0, 2, 99] {
        let input = format!(r#"{{"schema_version":{version}}}"#);
        let config = MidwayConfig::from_json_str(&input).unwrap_err();
        let state = MidwayState::from_json_str(&input).unwrap_err();
        assert!(matches!(config, ConfigError::UnsupportedVersion));
        assert!(matches!(state, StateError::UnsupportedVersion));
        assert_public_error(config);
        assert_public_error(state);
        assert!(serde_json::from_str::<MidwayConfig>(&input).is_err());
        assert!(serde_json::from_str::<MidwayState>(&input).is_err());
    }
}

#[test]
fn malformed() {
    for input in [
        "{",
        "null",
        "[]",
        "[1]",
        r#"{"schema_version":null}"#,
        r#"{"schema_version":"private-marker"}"#,
        r#"{"schema_version":1,"private-marker":true}"#,
        r#"{"schema_version":1,"schema_version":1}"#,
        r#"{"schema_version":1} {}"#,
    ] {
        assert_public_error(MidwayConfig::from_json_str(input).unwrap_err());
        assert_public_error(MidwayState::from_json_str(input).unwrap_err());
        assert!(serde_json::from_str::<MidwayConfig>(input).is_err());
        assert!(serde_json::from_str::<MidwayState>(input).is_err());
    }
    assert_public_error(MidwayConfig::from_json_str(r#"{"disable_host_runtime":0}"#).unwrap_err());
    for input in [
        "",
        "{}",
        r#"{"profiles":[]}"#,
        r#"{"schema_version":1,"profiles":[false]}"#,
    ] {
        assert_public_error(MidwayState::from_json_str(input).unwrap_err());
    }
}

#[test]
fn roundtrip() -> Result<(), ConfigError> {
    let config = MidwayConfig::from_json_str(r#"{"disable_host_runtime":false}"#)?;
    assert!(!config.disable_host_runtime);
    assert_eq!(config.schema_version, CONFIG_SCHEMA_VERSION);
    for original in [config, MidwayConfig::default()] {
        let json = original.to_json_string()?;
        assert_eq!(MidwayConfig::from_json_str(&json)?, original);
        assert_eq!(
            serde_json::from_str::<MidwayConfig>(&json).unwrap(),
            original
        );
    }
    Ok(())
}
