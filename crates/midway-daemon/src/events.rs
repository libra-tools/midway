//! Per-daemon event history and version-checked subscription streams.

use std::collections::VecDeque;
use std::io::{self, Read};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;

use midway_core::{RedactedString, SCHEMA_VERSION};
use midway_ipc::{IpcEnvelope, encode_frame};
use serde::{Deserialize, Serialize};

use crate::server::{MAX_PROTOCOL_VERSION, SessionIo, ShutdownWatch, SubscribeHandler};

/// Number of events retained for replay in one daemon lifetime.
pub const EVENT_RING_CAPACITY: usize = 256;

/// Payloads sent on a successfully negotiated SubscribeEvents connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum EventFrame {
    Subscribed {
        protocol_version: u32,
    },
    Event {
        seq: u64,
        name: String,
        detail: String,
    },
    Lagged {
        missed: u64,
        next_seq: u64,
    },
}

/// A failed publication leaves the sequence and retained history intact.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PublishError {
    #[error("event broker is closed")]
    Closed,
    #[error("event sequence is exhausted")]
    SequenceExhausted,
}

#[derive(Debug, Default)]
struct State {
    ring: VecDeque<Arc<EventFrame>>,
    latest: u64,
    subscribers: usize,
    closed: bool,
}

impl State {
    // An exclusive cursor also represents "after u64::MAX" without wrapping.
    fn read_after(&self, cursor: &mut u64) -> Option<Arc<EventFrame>> {
        if *cursor >= self.latest {
            return None;
        }
        let evicted_through = self.latest - self.ring.len() as u64;
        if *cursor < evicted_through {
            let missed = evicted_through - *cursor;
            *cursor = evicted_through;
            return Some(Arc::new(EventFrame::Lagged {
                missed,
                next_seq: evicted_through + 1,
            }));
        }
        let offset = (*cursor - evicted_through) as usize;
        let frame = self.ring.get(offset)?.clone();
        *cursor += 1;
        Some(frame)
    }
}

/// Shared history for the publishers and subscription workers of one server.
#[derive(Debug, Default)]
pub struct EventBroker {
    state: Mutex<State>,
    changed: Condvar,
}

impl EventBroker {
    /// Creates an empty, open broker. Its first publication receives sequence 1.
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Publishes a public event name and only the masked form of its sensitive detail.
    pub fn publish(
        &self,
        name: impl Into<String>,
        detail: RedactedString,
    ) -> Result<u64, PublishError> {
        let name = name.into();
        let detail = detail.to_string();
        let mut state = self.lock();
        if state.closed {
            return Err(PublishError::Closed);
        }
        let seq = state
            .latest
            .checked_add(1)
            .ok_or(PublishError::SequenceExhausted)?;
        if state.ring.len() == EVENT_RING_CAPACITY {
            state.ring.pop_front();
        }
        state
            .ring
            .push_back(Arc::new(EventFrame::Event { seq, name, detail }));
        state.latest = seq;
        drop(state);
        self.changed.notify_all();
        Ok(seq)
    }

    /// Number of events currently available for replay.
    pub fn retained_len(&self) -> usize {
        self.lock().ring.len()
    }

    /// Includes registered sessions until their EOF watchers have been joined.
    pub fn subscriber_count(&self) -> usize {
        self.lock().subscribers
    }

    /// Ends publication and wakes workers waiting for their next event.
    pub fn close(&self) {
        self.lock().closed = true;
        self.changed.notify_all();
    }

    fn disconnect(&self, disconnected: &AtomicBool) {
        // Synchronize with the predicate check before Condvar::wait releases this lock.
        let guard = self.lock();
        disconnected.store(true, Ordering::Relaxed);
        drop(guard);
        self.changed.notify_all();
    }

    fn next_frame(
        &self,
        cursor: &mut u64,
        disconnected: &AtomicBool,
        shutdown: &ShutdownWatch,
    ) -> Option<Arc<EventFrame>> {
        let mut state = self.lock();
        while !(state.closed || disconnected.load(Ordering::Relaxed) || shutdown.is_stopping()) {
            if let Some(frame) = state.read_after(cursor) {
                return Some(frame);
            }
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
        None
    }
}

fn write_frame(
    session: &mut dyn SessionIo,
    request_id: &str,
    payload: &EventFrame,
) -> io::Result<()> {
    let frame = encode_frame(&IpcEnvelope {
        schema_version: SCHEMA_VERSION.to_owned(),
        request_id: request_id.to_owned(),
        payload,
    })
    .map_err(io::Error::other)?;
    session.write_all(&frame)?;
    session.flush()
}

impl SubscribeHandler for EventBroker {
    fn on_server_shutdown(&self) {
        self.close();
    }

    fn on_subscribe(
        &self,
        mut session: Box<dyn SessionIo>,
        request_id: String,
        since: Option<u64>,
        shutdown: ShutdownWatch,
    ) {
        let mut cursor = {
            let mut state = self.lock();
            if state.closed || shutdown.is_stopping() {
                drop(state);
                session.shutdown_io();
                return;
            }
            state.subscribers += 1;
            since.unwrap_or(state.latest)
        };

        let disconnected = AtomicBool::new(false);
        thread::scope(|scope| {
            let ack = EventFrame::Subscribed {
                protocol_version: MAX_PROTOCOL_VERSION,
            };
            let watcher = write_frame(&mut *session, &request_id, &ack)
                .and_then(|()| session.try_clone_reader())
                .and_then(|mut reader| {
                    let disconnected = &disconnected;
                    thread::Builder::new().spawn_scoped(scope, move || {
                        let mut buffer = [0; 256];
                        while let Ok(1..) = reader.read(&mut buffer) {}
                        self.disconnect(disconnected);
                    })
                });

            if watcher.is_ok() {
                while let Some(frame) = self.next_frame(&mut cursor, &disconnected, &shutdown) {
                    if write_frame(&mut *session, &request_id, &frame).is_err() {
                        break;
                    }
                }
            }
            self.disconnect(&disconnected);
            session.shutdown_io();
            if let Ok(watcher) = watcher {
                let _ = watcher.join();
            }
        });
        self.lock().subscribers -= 1;
    }
}
