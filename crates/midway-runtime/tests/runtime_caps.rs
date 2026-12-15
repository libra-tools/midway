use std::process::Command;

use midway_runtime::{
    CapabilityRequest, FakeRuntime, RuntimeCapability, RuntimeCaps, RuntimeError,
};

#[test]
fn missing_capability_keeps_zero_resources() {
    let runtime = FakeRuntime::new(RuntimeCaps::none());
    let before = runtime.status();
    assert_eq!(before.resources, 0);
    assert_eq!(before.probes_started, 0);

    let error = runtime
        .query(CapabilityRequest {
            capability: RuntimeCapability::Containers,
        })
        .expect_err("missing capability");
    assert!(matches!(error, RuntimeError::CapabilityUndeclared));
    let midway_error = error.midway_error();
    let details = midway_error.details();
    assert_eq!(details.code, "MW-RT-001");
    assert_eq!(details.exit_code, 30);
    assert!(!details.retryable);

    let after = runtime.status();
    assert_eq!(after.resources, 0);
    assert_eq!(after.probes_started, 0);
}

#[test]
fn declared_capability_still_stores_nothing() {
    let runtime = FakeRuntime::new(RuntimeCaps::none().with(RuntimeCapability::Containers));
    runtime
        .query(CapabilityRequest {
            capability: RuntimeCapability::Containers,
        })
        .expect("declared capability");
    assert_eq!(runtime.status().resources, 0);
    assert_eq!(runtime.status().probes_started, 0);
}

#[test]
fn package_depends_only_on_core_serde_and_thiserror() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace = manifest_dir
        .parent()
        .and_then(|path| path.parent())
        .expect("workspace root");
    let output = Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(workspace)
        .output()
        .expect("cargo metadata");
    assert!(output.status.success(), "cargo metadata failed");
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("metadata json");
    let package = metadata["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .find(|package| package["name"] == "midway-runtime")
        .expect("midway-runtime package");
    let mut normal = package["dependencies"]
        .as_array()
        .expect("dependencies")
        .iter()
        .filter(|dep| dep["kind"].is_null())
        .map(|dep| dep["name"].as_str().expect("dep name").to_string())
        .collect::<Vec<_>>();
    normal.sort();
    assert_eq!(
        normal,
        vec![
            "midway-core".to_string(),
            "serde".to_string(),
            "thiserror".to_string()
        ]
    );
}
