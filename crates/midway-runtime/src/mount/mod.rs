//! In-memory mount judgment. This module reads path metadata and never mounts.

use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};

use midway_core::{ErrorCode, MidwayError};

use crate::lifecycle::CancelFlag;

/// One committed mount. The record does not name a host mount point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountRecord {
    /// Resolved path, strictly inside the canonical allowed root.
    pub path: PathBuf,
}

/// Failure from a mount call that stored no record.
#[derive(Debug, thiserror::Error)]
pub enum MountError {
    /// The mount capability bit is unset.
    #[error("Requested runtime capability is not declared")]
    CapabilityUndeclared,
    /// The caller cancelled before the record was stored.
    #[error("Cancelled before commit")]
    Cancelled,
    /// The path is not strictly inside the allowed root, or could not be resolved.
    #[error("Mount path escaped the allowed root")]
    PathEscaped,
}

impl MountError {
    /// Maps this error onto the catalog code owned by `midway-core`.
    pub fn midway_error(&self) -> MidwayError {
        match self {
            Self::CapabilityUndeclared => MidwayError::new(
                ErrorCode::CapabilityUndeclared,
                "Requested runtime capability is not declared",
            ),
            Self::Cancelled => {
                MidwayError::new(ErrorCode::CancelledBeforeCommit, "Cancelled before commit")
            }
            Self::PathEscaped => MidwayError::new(
                ErrorCode::MountPathEscaped,
                "Mount path escaped the allowed root",
            ),
        }
    }
}

/// Decides whether `requested` may commit as a mount inside `allowed_root`.
///
/// Capability is checked first, then cancellation, then path confinement.
/// An error means the caller must not store a record.
pub(crate) fn commit_mount(
    allowed_root: &Path,
    requested: &Path,
    cancel: CancelFlag,
    mount_declared: bool,
) -> Result<MountRecord, MountError> {
    if !mount_declared {
        return Err(MountError::CapabilityUndeclared);
    }
    if cancel.is_cancelled() {
        return Err(MountError::Cancelled);
    }
    let path = confine(allowed_root, requested)?;
    Ok(MountRecord { path })
}

/// Resolves `requested` one component at a time and keeps it inside `allowed_root`.
///
/// The walk starts at the filesystem root, so it is outside the allowed root
/// until it enters. After it enters, any step that leaves fails at once.
fn confine(allowed_root: &Path, requested: &Path) -> Result<PathBuf, MountError> {
    if !allowed_root.is_absolute() || !requested.is_absolute() {
        return Err(MountError::PathEscaped);
    }
    let root = fs::canonicalize(allowed_root).map_err(|_| MountError::PathEscaped)?;

    let mut current = PathBuf::new();
    let mut entered = false;
    let mut missing = false;
    for component in requested.components() {
        // Only the final component may be missing.
        if missing && component != Component::CurDir {
            return Err(MountError::PathEscaped);
        }
        match component {
            Component::CurDir => continue,
            // A Windows prefix is not a path on its own until its root follows.
            Component::Prefix(_) => {
                current.push(component);
                continue;
            }
            Component::RootDir | Component::Normal(_) => {
                current.push(component);
                match resolve_existing(&current)? {
                    Some(resolved) => current = resolved,
                    None => missing = true,
                }
            }
            Component::ParentDir => {
                if let Some(resolved) = resolve_existing(&current)? {
                    current = resolved;
                }
                if !current.pop() {
                    return Err(MountError::PathEscaped);
                }
            }
        }
        if current.starts_with(&root) {
            entered = true;
        } else if entered {
            return Err(MountError::PathEscaped);
        }
    }

    if current == root || !current.starts_with(&root) {
        return Err(MountError::PathEscaped);
    }
    Ok(current)
}

/// Canonicalizes `path`, or returns `None` when nothing has that name.
///
/// A dangling symlink has a name, so it fails instead of counting as missing.
/// Its target could be created outside the allowed root later.
fn resolve_existing(path: &Path) -> Result<Option<PathBuf>, MountError> {
    match fs::symlink_metadata(path) {
        Ok(_) => fs::canonicalize(path)
            .map(Some)
            .map_err(|_| MountError::PathEscaped),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(MountError::PathEscaped),
    }
}
