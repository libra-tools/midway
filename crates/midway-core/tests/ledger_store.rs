//! Resource ledger persistence and isolation checks.

use std::fs;

use midway_core::{
    LEDGER_FILE_NAME, LedgerError, MidwayError, MidwayPaths, ResourceKind, ResourceLedger,
    ResourcePhase, ResourceRecord, load_ledger, save_ledger,
};
use tempfile::TempDir;

fn isolated_paths(id: &str) -> (TempDir, MidwayPaths) {
    let dir = TempDir::new().expect("create temporary ledger directory");
    let paths = MidwayPaths::isolated_for_test(dir.path(), id).expect("isolate ledger paths");
    (dir, paths)
}

#[test]
fn empty_ledger_roundtrip_has_schema_1_and_zero_records() {
    let (_dir, paths) = isolated_paths("ledger-empty");
    let target = paths.home.join(LEDGER_FILE_NAME);
    let ledger = ResourceLedger::new();

    save_ledger(&paths, &target, &ledger).expect("save empty ledger");
    let loaded = load_ledger(&paths, &target).expect("load empty ledger");

    assert_eq!(loaded.schema_version, 1);
    assert!(loaded.records.is_empty());
    assert_eq!(loaded, ledger);
}

#[test]
fn committed_record_roundtrip_preserves_all_fields() {
    let (_dir, paths) = isolated_paths("ledger-committed");
    let target = paths.home.join(LEDGER_FILE_NAME);
    let mut ledger = ResourceLedger::new();
    ledger.records.push(ResourceRecord {
        id: "container-42".into(),
        kind: ResourceKind::Container,
        owner: "project-alpha".into(),
        phase: ResourcePhase::Committed,
    });

    save_ledger(&paths, &target, &ledger).expect("save committed record");
    let loaded = load_ledger(&paths, &target).expect("load committed record");

    assert_eq!(loaded, ledger);
}

#[test]
fn schema_version_2_returns_mw_led_001_without_modifying_file() {
    let (_dir, paths) = isolated_paths("ledger-future");
    let target = paths.home.join(LEDGER_FILE_NAME);
    let original: &[u8] = br#"{"schema_version":2,"records":[],"future_field":true}"#;
    fs::write(&target, original).expect("write version 2 ledger");

    let error = load_ledger(&paths, &target).expect_err("reject version 2 on load");
    assert!(matches!(error, LedgerError::UnsupportedSchema));
    assert_eq!(MidwayError::from(error).details().code, "MW-LED-001");
    assert_eq!(fs::read(&target).expect("read ledger after load"), original);

    let future = ResourceLedger {
        schema_version: 2,
        records: Vec::new(),
    };
    let error = save_ledger(&paths, &target, &future).expect_err("reject version 2 on save");
    assert!(matches!(error, LedgerError::UnsupportedSchema));
    assert_eq!(MidwayError::from(error).details().code, "MW-LED-001");
    assert_eq!(fs::read(&target).expect("read ledger after save"), original);
}

#[test]
fn target_outside_isolation_root_is_rejected_without_creating_file() {
    let (_dir, paths) = isolated_paths("ledger-outside");
    let outside = TempDir::new().expect("create directory outside isolation root");
    let target = outside.path().join(LEDGER_FILE_NAME);

    assert!(matches!(
        save_ledger(&paths, &target, &ResourceLedger::new()),
        Err(LedgerError::OutsideIsolationRoot)
    ));
    assert!(matches!(
        load_ledger(&paths, &target),
        Err(LedgerError::OutsideIsolationRoot)
    ));
    assert!(!target.try_exists().expect("inspect outside target"));
}
