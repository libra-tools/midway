//! Pure reconciliation planning for observed and ledger-owned resources.

use midway_core::MidwayError;
use midway_core::ledger::{
    LedgerError, ObservedResource, ReconcileAction, ReconcileItem, ResourceKind, ResourceLedger,
    ResourcePhase, ResourceRecord, reconcile, reconcile_into,
};

#[test]
fn committed_present_in_observed_yields_keep() {
    let ledger = ResourceLedger {
        schema_version: 1,
        records: vec![ResourceRecord {
            id: "container-42".into(),
            kind: ResourceKind::Container,
            owner: "project-alpha".into(),
            phase: ResourcePhase::Committed,
        }],
    };
    let observed = [ObservedResource {
        id: "container-42".into(),
        kind: "container".into(),
    }];

    let plan = reconcile(&ledger, &observed).expect("reconcile committed observed resource");

    assert_eq!(
        plan,
        vec![ReconcileItem {
            id: "container-42".into(),
            kind: ResourceKind::Container,
            action: ReconcileAction::Keep,
        }]
    );
}

#[test]
fn committed_missing_from_observed_yields_cleanup_without_mutating_ledger() {
    let ledger = ResourceLedger {
        schema_version: 1,
        records: vec![ResourceRecord {
            id: "container-42".into(),
            kind: ResourceKind::Container,
            owner: "project-alpha".into(),
            phase: ResourcePhase::Committed,
        }],
    };
    let original = ledger.clone();

    let plan = reconcile(&ledger, &[]).expect("reconcile missing committed resource");

    assert_eq!(
        plan,
        vec![ReconcileItem {
            id: "container-42".into(),
            kind: ResourceKind::Container,
            action: ReconcileAction::Cleanup,
        }]
    );
    assert_eq!(ledger, original);
}

#[test]
fn observed_missing_from_ledger_yields_adopt() {
    let ledger = ResourceLedger::new();
    let observed = [ObservedResource {
        id: "vm-7".into(),
        kind: "vm".into(),
    }];

    let plan = reconcile(&ledger, &observed).expect("reconcile unrecorded observed resource");

    assert_eq!(
        plan,
        vec![ReconcileItem {
            id: "vm-7".into(),
            kind: ResourceKind::Vm,
            action: ReconcileAction::Adopt,
        }]
    );
}

#[test]
fn pending_missing_from_observed_yields_cleanup() {
    let ledger = ResourceLedger {
        schema_version: 1,
        records: vec![ResourceRecord {
            id: "network-3".into(),
            kind: ResourceKind::Network,
            owner: "project-alpha".into(),
            phase: ResourcePhase::Pending,
        }],
    };

    let plan = reconcile(&ledger, &[]).expect("reconcile missing pending resource");

    assert_eq!(
        plan,
        vec![ReconcileItem {
            id: "network-3".into(),
            kind: ResourceKind::Network,
            action: ReconcileAction::Cleanup,
        }]
    );
}

#[test]
fn unknown_observed_kind_returns_mw_led_002_with_empty_plan() {
    let ledger = ResourceLedger::new();
    let observed = [
        ObservedResource {
            id: "container-42".into(),
            kind: "container".into(),
        },
        ObservedResource {
            id: "mystery-1".into(),
            kind: "mystery".into(),
        },
    ];
    let mut plan = vec![ReconcileItem {
        id: "stale-plan-entry".into(),
        kind: ResourceKind::Port,
        action: ReconcileAction::Keep,
    }];

    let error = reconcile_into(&ledger, &observed, &mut plan)
        .expect_err("reject unknown observed resource kind");

    assert!(matches!(error, LedgerError::UnknownKind));
    assert!(plan.is_empty());
    let error = MidwayError::from(error);
    assert_eq!(error.details().code, "MW-LED-002");
    assert_eq!(error.details().exit_code, 50);
}
