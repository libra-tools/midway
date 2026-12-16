//! Pure reconciliation of the resource ledger against caller-supplied observations.
//!
//! Nothing here reads or writes files, enumerates processes, or changes the ledger.

use std::collections::HashSet;

use super::{LedgerError, ResourceKind, ResourceLedger, ResourcePhase};

/// A resource the caller saw, with its kind still unvalidated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedResource {
    pub id: String,
    pub kind: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReconcileAction {
    Keep,
    Cleanup,
    Adopt,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconcileItem {
    pub id: String,
    pub kind: ResourceKind,
    pub action: ReconcileAction,
}

/// Parses the exact lowercase kind names used by the ledger document.
pub fn parse_resource_kind(raw: &str) -> Result<ResourceKind, LedgerError> {
    match raw {
        "container" => Ok(ResourceKind::Container),
        "vm" => Ok(ResourceKind::Vm),
        "network" => Ok(ResourceKind::Network),
        "process" => Ok(ResourceKind::Process),
        "port" => Ok(ResourceKind::Port),
        _ => Err(LedgerError::UnknownKind),
    }
}

/// Replaces the contents of `plan` with the actions that reconcile `ledger`
/// with `observed`.
///
/// Resources match by `id` alone, and a matched item reports the ledger's kind.
/// Ledger records come first, in ledger order, followed by adoptions in observed
/// order. If any observed kind is unknown, `plan` is left empty.
pub fn reconcile_into(
    ledger: &ResourceLedger,
    observed: &[ObservedResource],
    plan: &mut Vec<ReconcileItem>,
) -> Result<(), LedgerError> {
    plan.clear();

    // Validate every kind before planning, so an error never leaves a partial plan.
    let parsed_observed = observed
        .iter()
        .map(|resource| Ok((resource.id.as_str(), parse_resource_kind(&resource.kind)?)))
        .collect::<Result<Vec<(&str, ResourceKind)>, LedgerError>>()?;

    let observed_ids: HashSet<&str> = parsed_observed.iter().map(|(id, _)| *id).collect();
    let recorded_ids: HashSet<&str> = ledger
        .records
        .iter()
        .map(|record| record.id.as_str())
        .collect();

    for record in &ledger.records {
        let present = observed_ids.contains(record.id.as_str());
        let action = match (record.phase, present) {
            (ResourcePhase::Pending | ResourcePhase::Committed, true) => ReconcileAction::Keep,
            (ResourcePhase::Pending | ResourcePhase::Committed, false)
            | (ResourcePhase::Released, true) => ReconcileAction::Cleanup,
            // Already released and gone.
            (ResourcePhase::Released, false) => continue,
        };
        plan.push(ReconcileItem {
            id: record.id.clone(),
            kind: record.kind,
            action,
        });
    }

    for (id, kind) in parsed_observed {
        if !recorded_ids.contains(id) {
            plan.push(ReconcileItem {
                id: id.to_string(),
                kind,
                action: ReconcileAction::Adopt,
            });
        }
    }

    Ok(())
}

/// Returns the plan built by [`reconcile_into`].
pub fn reconcile(
    ledger: &ResourceLedger,
    observed: &[ObservedResource],
) -> Result<Vec<ReconcileItem>, LedgerError> {
    let mut plan = Vec::new();
    reconcile_into(ledger, observed, &mut plan)?;
    Ok(plan)
}
