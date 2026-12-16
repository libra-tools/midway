pub mod budget;
pub mod document;
pub mod path;

pub use budget::{
    ArchiveEntryMeta, MAX_ARCHIVE_ENTRIES, MAX_ARCHIVE_ENTRY_BYTES, MAX_ARCHIVE_TOTAL_BYTES,
    MAX_COMPRESSION_RATIO, check_archive_budget,
};
pub use document::{MAX_DOCUMENT_BYTES, MAX_DOCUMENT_DEPTH, check_document_budget};
pub use path::check_archive_entry_path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum BoundsError {
    #[error("Archive entry count, size, or compression ratio exceeds budget")]
    ArchiveBudgetExceeded,
    #[error("Archive entry path or link target escaped destination")]
    ArchivePathEscaped,
    #[error("Document exceeds byte or nesting depth budget")]
    DocumentBudgetExceeded,
}

impl From<BoundsError> for crate::MidwayError {
    fn from(error: BoundsError) -> Self {
        match error {
            BoundsError::ArchiveBudgetExceeded => {
                Self::new(crate::ErrorCode::ArchiveBudgetExceeded, error.to_string())
            }
            BoundsError::ArchivePathEscaped => {
                Self::new(crate::ErrorCode::ArchivePathEscaped, error.to_string())
            }
            BoundsError::DocumentBudgetExceeded => {
                Self::new(crate::ErrorCode::DocumentBudgetExceeded, error.to_string())
            }
        }
    }
}
