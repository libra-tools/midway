//! Archive budgets checked against declared metadata before anything is written.

use super::BoundsError;

/// Maximum number of entries in one archive.
pub const MAX_ARCHIVE_ENTRIES: usize = 10_000;
/// Maximum declared uncompressed size of one entry (64 MiB).
pub const MAX_ARCHIVE_ENTRY_BYTES: u64 = 67_108_864;
/// Maximum declared uncompressed size of all entries together (256 MiB).
pub const MAX_ARCHIVE_TOTAL_BYTES: u64 = 268_435_456;
/// Maximum ratio of declared uncompressed size to compressed size.
pub const MAX_COMPRESSION_RATIO: u64 = 100;

/// Sizes an archive declares for one entry, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArchiveEntryMeta {
    pub declared_uncompressed: u64,
    pub compressed: u64,
}

/// Checks entry count, sizes, and compression ratios against the archive budget.
///
/// Entries with a compressed size of zero are rejected, even if they declare no
/// content. `_on_write` is never called, whether the check passes or fails.
pub fn check_archive_budget<F: FnMut()>(
    entries: &[ArchiveEntryMeta],
    _on_write: F,
) -> Result<(), BoundsError> {
    if entries.len() > MAX_ARCHIVE_ENTRIES {
        return Err(BoundsError::ArchiveBudgetExceeded);
    }

    let mut total: u64 = 0;
    for entry in entries {
        if entry.compressed == 0 || entry.declared_uncompressed > MAX_ARCHIVE_ENTRY_BYTES {
            return Err(BoundsError::ArchiveBudgetExceeded);
        }

        // Multiply in u128: dividing would truncate, and a u64 product could overflow.
        let ratio_limit = u128::from(entry.compressed) * u128::from(MAX_COMPRESSION_RATIO);
        if u128::from(entry.declared_uncompressed) > ratio_limit {
            return Err(BoundsError::ArchiveBudgetExceeded);
        }

        total = total
            .checked_add(entry.declared_uncompressed)
            .ok_or(BoundsError::ArchiveBudgetExceeded)?;
        if total > MAX_ARCHIVE_TOTAL_BYTES {
            return Err(BoundsError::ArchiveBudgetExceeded);
        }
    }

    Ok(())
}
