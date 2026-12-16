//! Versioned ledger of resources owned by Midway, stored inside the isolation root.

use std::{
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{ErrorCode, MidwayError, MidwayPaths};

pub mod reconcile;

pub use reconcile::{
    ObservedResource, ReconcileAction, ReconcileItem, parse_resource_kind, reconcile,
    reconcile_into,
};

pub const LEDGER_SCHEMA_VERSION: u32 = 1;
pub const LEDGER_FILE_NAME: &str = "resources.json";

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourceKind {
    Container,
    Vm,
    Network,
    Process,
    Port,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourcePhase {
    Pending,
    Committed,
    Released,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceRecord {
    pub id: String,
    pub kind: ResourceKind,
    pub owner: String,
    pub phase: ResourcePhase,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceLedger {
    pub schema_version: u32,
    pub records: Vec<ResourceRecord>,
}

impl Default for ResourceLedger {
    fn default() -> Self {
        Self::new()
    }
}

impl ResourceLedger {
    pub fn new() -> Self {
        Self {
            schema_version: LEDGER_SCHEMA_VERSION,
            records: Vec::new(),
        }
    }

    /// Parses a ledger, checking the version before the version 1 fields.
    ///
    /// A document from another schema version therefore reports
    /// [`LedgerError::UnsupportedSchema`] even when its fields are unknown here.
    pub fn from_json_str(input: &str) -> Result<Self, LedgerError> {
        let value: Value = serde_json::from_str(input).map_err(|_| LedgerError::InvalidDocument)?;
        match value.get("schema_version") {
            Some(Value::Number(version)) => {
                // Negative and fractional numbers are versions we do not support either.
                if version.as_u64() != Some(u64::from(LEDGER_SCHEMA_VERSION)) {
                    return Err(LedgerError::UnsupportedSchema);
                }
            }
            _ => return Err(LedgerError::InvalidDocument),
        }
        // As with state, accept only named fields, never positional arrays.
        if let Some(Value::Array(records)) = value.get("records")
            && !records.iter().all(Value::is_object)
        {
            return Err(LedgerError::InvalidDocument);
        }
        serde_json::from_value(value).map_err(|_| LedgerError::InvalidDocument)
    }

    pub fn to_json_string(&self) -> Result<String, LedgerError> {
        serde_json::to_string_pretty(self).map_err(|_| LedgerError::Io)
    }
}

// Messages omit paths and OS errors, which may contain secrets.
#[derive(Debug, thiserror::Error)]
pub enum LedgerError {
    #[error("Unsupported resource ledger schema version")]
    UnsupportedSchema,
    #[error("Unknown observed resource kind for reconciliation")]
    UnknownKind,
    #[error("Invalid resource ledger document")]
    InvalidDocument,
    #[error("Ledger path is outside isolation root")]
    OutsideIsolationRoot,
    #[error("Ledger storage I/O failed")]
    Io,
}

impl From<LedgerError> for MidwayError {
    fn from(error: LedgerError) -> Self {
        let code = match error {
            LedgerError::UnsupportedSchema => ErrorCode::UnsupportedLedgerSchema,
            LedgerError::UnknownKind => ErrorCode::UnknownLedgerKind,
            LedgerError::InvalidDocument => ErrorCode::InvalidConfig,
            LedgerError::OutsideIsolationRoot => ErrorCode::UnsafeConfigPath,
            LedgerError::Io => ErrorCode::Internal,
        };
        Self::new(code, error.to_string())
    }
}

/// Atomically replaces the ledger at `target` and returns its resolved path.
///
/// `target` must resolve inside `paths.home`. On failure, any ledger already
/// stored there is left unchanged.
pub fn save_ledger(
    paths: &MidwayPaths,
    target: &Path,
    ledger: &ResourceLedger,
) -> Result<PathBuf, LedgerError> {
    if ledger.schema_version != LEDGER_SCHEMA_VERSION {
        return Err(LedgerError::UnsupportedSchema);
    }
    let resolved = paths
        .ensure_isolated_write_target(target)
        .map_err(|_| LedgerError::OutsideIsolationRoot)?;
    let json = ledger.to_json_string()?;
    if let Some(parent) = resolved.parent() {
        fs::create_dir_all(parent).map_err(|_| LedgerError::Io)?;
    }
    write_atomic(&resolved, json.as_bytes()).map_err(|_| LedgerError::Io)?;
    Ok(resolved)
}

/// Reads the ledger at `target` without ever modifying the file.
///
/// `target` must resolve inside `paths.home`.
pub fn load_ledger(paths: &MidwayPaths, target: &Path) -> Result<ResourceLedger, LedgerError> {
    let resolved = paths
        .ensure_isolated_write_target(target)
        .map_err(|_| LedgerError::OutsideIsolationRoot)?;
    let raw = fs::read_to_string(&resolved).map_err(|_| LedgerError::Io)?;
    ResourceLedger::from_json_str(&raw)
}

fn write_atomic(target: &Path, bytes: &[u8]) -> io::Result<()> {
    let (temp, mut file) = create_temp_sibling(target)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    // Close the handle first: Windows may refuse to rename or delete an open file.
    drop(file);
    let result = written.and_then(|()| fs::rename(&temp, target));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// Creates `<target>.tmp.<pid>.<counter>` next to `target`.
fn create_temp_sibling(target: &Path) -> io::Result<(PathBuf, File)> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    loop {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut name = OsString::from(target.as_os_str());
        name.push(format!(".tmp.{}.{counter}", std::process::id()));
        let temp = PathBuf::from(name);
        match options.open(&temp) {
            Ok(file) => return Ok((temp, file)),
            // A crashed process with the same id may have left this name behind.
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
}
