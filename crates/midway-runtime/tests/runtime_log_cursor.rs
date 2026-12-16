use std::collections::VecDeque;

use midway_runtime::{LogCursor, LogEntry, LogEvent};

#[test]
fn cursor_positions_are_independent_after_copy() {
    assert_eq!(LogCursor::new().position(), 0);
    let original = LogCursor::from_position(42);
    assert_eq!(original.position(), 42);

    let mut copy = original;
    copy.set_position(73);
    assert_eq!(copy.position(), 73);
    assert_eq!(original.position(), 42);
}

/// A two-entry log implemented entirely through the public runtime types.
#[derive(Default)]
struct BoundedLog {
    entries: VecDeque<LogEntry>,
}

impl BoundedLog {
    fn append(&mut self, bytes: &[u8]) {
        let seq = self.entries.back().map_or(1, |entry| entry.seq + 1);
        if self.entries.len() == 2 {
            self.entries.pop_front();
        }
        self.entries.push_back(LogEntry {
            seq,
            bytes: bytes.to_vec(),
        });
    }

    fn read(&self, cursor: &mut LogCursor) -> Option<LogEvent> {
        let next_seq = self.entries.front()?.seq;
        let position = cursor.position();
        if position < next_seq - 1 {
            cursor.set_position(next_seq - 1);
            return Some(LogEvent::Lagged {
                missed: next_seq - 1 - position,
                next_seq,
            });
        }

        let entry = self.entries.iter().find(|entry| entry.seq > position)?;
        cursor.set_position(entry.seq);
        Some(LogEvent::Entry(entry.clone()))
    }
}

fn assert_entry(log: &BoundedLog, cursor: &mut LogCursor, seq: u64, bytes: &[u8]) {
    assert_eq!(
        log.read(cursor),
        Some(LogEvent::Entry(LogEntry {
            seq,
            bytes: bytes.to_vec(),
        }))
    );
    assert_eq!(cursor.position(), seq);
}

#[test]
fn subscribers_and_saved_cursor_read_in_order_independently() {
    let mut log = BoundedLog::default();
    let mut first = LogCursor::new();
    let mut second = LogCursor::new();
    log.append(b"one");
    log.append(b"two");

    assert_entry(&log, &mut first, 1, b"one");
    let mut saved = first;
    assert_entry(&log, &mut first, 2, b"two");
    assert_eq!(log.read(&mut first), None);
    assert_eq!(first.position(), 2);

    assert_entry(&log, &mut second, 1, b"one");
    assert_entry(&log, &mut saved, 2, b"two");
    assert_entry(&log, &mut second, 2, b"two");
    assert_eq!(log.read(&mut saved), None);
    assert_eq!(log.read(&mut second), None);
}

#[test]
fn lag_is_reported_once_before_retained_entries() {
    let mut log = BoundedLog::default();
    let mut cursor = LogCursor::new();
    log.append(b"one");
    assert_entry(&log, &mut cursor, 1, b"one");

    log.append(b"two");
    log.append(b"three");
    log.append(b"four");
    log.append(b"five");

    assert_eq!(
        log.read(&mut cursor),
        Some(LogEvent::Lagged {
            missed: 2,
            next_seq: 4,
        })
    );
    assert_eq!(cursor.position(), 3);
    assert_entry(&log, &mut cursor, 4, b"four");
    assert_entry(&log, &mut cursor, 5, b"five");
    assert_eq!(log.read(&mut cursor), None);
}
