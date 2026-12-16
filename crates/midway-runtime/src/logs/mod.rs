//! Bounded in-memory container log ring. It is separate from the daemon event ring.

use std::collections::VecDeque;

use midway_core::{ErrorCode, MidwayError};

use crate::lifecycle::CancelFlag;

/// Most entries the ring retains. Appending past it evicts the oldest entry.
pub(crate) const LOG_RING_CAPACITY: usize = 256;

/// Longest entry the ring accepts, in bytes.
pub(crate) const MAX_LOG_ENTRY_BYTES: usize = 16_384;

/// One stored log entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    /// Sequence number assigned when the entry commits. The first entry is 1.
    pub seq: u64,
    /// Entry content, stored as the caller supplied it.
    pub bytes: Vec<u8>,
}

/// One item read through a [`LogCursor`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogEvent {
    /// The next retained entry.
    Entry(LogEntry),
    /// Entries were evicted before this cursor read them.
    Lagged {
        /// How many unread entries were evicted.
        missed: u64,
        /// Sequence number of the oldest retained entry, which is read next.
        next_seq: u64,
    },
}

/// Read position of one log subscriber.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LogCursor {
    /// Last sequence number this cursor has passed. 0 means nothing was read.
    next_seq: u64,
}

impl LogCursor {
    /// A cursor placed before the first entry.
    pub const fn new() -> Self {
        Self { next_seq: 0 }
    }
}

/// Failure from a log call. A failed append stores no entry.
#[derive(Debug, thiserror::Error)]
pub enum LogError {
    /// The logs capability bit is unset.
    #[error("Requested runtime capability is not declared")]
    CapabilityUndeclared,
    /// The caller cancelled before the entry was stored.
    #[error("Cancelled before commit")]
    Cancelled,
    /// The entry is longer than 16384 bytes.
    #[error("Log entry exceeds 16384 bytes")]
    EntryTooLarge,
}

impl LogError {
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
            Self::EntryTooLarge => {
                MidwayError::new(ErrorCode::LogEntryTooLarge, "Log entry exceeds 16384 bytes")
            }
        }
    }
}

/// Retained log entries, oldest first, with contiguous sequence numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LogRing {
    entries: VecDeque<LogEntry>,
    /// Sequence number of the newest entry. 0 means nothing was appended.
    latest: u64,
}

impl LogRing {
    /// An empty ring.
    pub(crate) const fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            latest: 0,
        }
    }

    /// Stores `bytes` as the newest entry and returns its sequence number.
    ///
    /// Capability is checked first, then cancellation, then entry length. An
    /// error stores nothing and does not advance the sequence number.
    pub(crate) fn append(
        &mut self,
        bytes: &[u8],
        cancel: CancelFlag,
        logs_declared: bool,
    ) -> Result<u64, LogError> {
        if !logs_declared {
            return Err(LogError::CapabilityUndeclared);
        }
        if cancel.is_cancelled() {
            return Err(LogError::Cancelled);
        }
        if bytes.len() > MAX_LOG_ENTRY_BYTES {
            return Err(LogError::EntryTooLarge);
        }
        let seq = self.latest.saturating_add(1);
        if self.entries.len() == LOG_RING_CAPACITY {
            self.entries.pop_front();
        }
        self.entries.push_back(LogEntry {
            seq,
            bytes: bytes.to_vec(),
        });
        self.latest = seq;
        Ok(seq)
    }

    /// Reads the next event for `cursor` and advances it.
    ///
    /// Returns `None` when the cursor has caught up. A cursor that fell behind
    /// the oldest retained entry gets one `Lagged` event before reading resumes.
    pub(crate) fn read_next(
        &self,
        cursor: &mut LogCursor,
        logs_declared: bool,
    ) -> Result<Option<LogEvent>, LogError> {
        if !logs_declared {
            return Err(LogError::CapabilityUndeclared);
        }
        if cursor.next_seq >= self.latest {
            return Ok(None);
        }
        let evicted_through = self.latest - self.entries.len() as u64;
        if cursor.next_seq < evicted_through {
            let missed = evicted_through - cursor.next_seq;
            cursor.next_seq = evicted_through;
            return Ok(Some(LogEvent::Lagged {
                missed,
                next_seq: evicted_through + 1,
            }));
        }
        let offset = (cursor.next_seq - evicted_through) as usize;
        let Some(entry) = self.entries.get(offset).cloned() else {
            return Ok(None);
        };
        cursor.next_seq += 1;
        Ok(Some(LogEvent::Entry(entry)))
    }

    /// Number of entries currently retained.
    pub(crate) fn retained_len(&self) -> usize {
        self.entries.len()
    }
}

impl LogCursor {
    /// Constructs a cursor positioned immediately after `last_seq`.
    pub const fn from_position(last_seq: u64) -> Self {
        Self { next_seq: last_seq }
    }

    /// Last sequence number this cursor has passed, or `0` before any read.
    pub const fn position(self) -> u64 {
        self.next_seq
    }

    /// Updates the last sequence number this cursor has passed.
    pub fn set_position(&mut self, last_seq: u64) {
        self.next_seq = last_seq;
    }
}
