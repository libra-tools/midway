//! Follow the daemon's v1 subscription stream, including retained history.

use std::io::{self, Read, Write};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;

use clap::Args;
use midway_core::config::load_toml;
use midway_core::{Envelope, ErrorCode, MidwayError, MidwayPaths, RedactedString, SCHEMA_VERSION};
use midway_daemon::{DaemonClient, DaemonRequest, MAX_PROTOCOL_VERSION};
use serde::{Deserialize, Serialize};

use super::CommandOutput;

const REQUEST_ID: &str = "cli-events";
const MAX_FRAME_BYTES: usize = 1_048_576;
const MAX_JSON_DEPTH: usize = 32;

#[derive(Debug, Args)]
pub(crate) struct EventsArgs {
    /// Replay events strictly after SEQ. Omit to follow new events only.
    #[arg(long, value_name = "SEQ")]
    since: Option<u64>,
    /// Stop after N records, including lag notices. Must be positive.
    #[arg(long, value_name = "N")]
    limit: Option<usize>,
}

#[derive(Serialize)]
struct WireEnvelope<T> {
    schema_version: &'static str,
    request_id: &'static str,
    payload: T,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireReplyEnvelope<T> {
    schema_version: String,
    request_id: String,
    payload: T,
}

#[derive(Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
enum SubscribeFrame {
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
    Unsupported {
        #[serde(rename = "code")]
        _code: String,
        min: u32,
        max: u32,
    },
}

enum FrameRead {
    CleanEof,
    Frame(SubscribeFrame),
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Record {
    Event {
        seq: u64,
        name: String,
        detail: RedactedString,
    },
    Lagged {
        missed: u64,
        next_seq: u64,
    },
}

pub(crate) fn run(json: bool, args: EventsArgs) -> Result<CommandOutput, MidwayError> {
    if args.limit == Some(0) {
        return Err(MidwayError::new(
            ErrorCode::InvalidArguments,
            "Event limit must be at least 1",
        )
        .with_hint("Specify --limit with a positive integer or omit it to follow the stream."));
    }
    let paths = MidwayPaths::from_env()?;
    paths.ensure_isolated_config_path()?;
    load_toml(&paths.config_path)?;

    let stream = Arc::new(Stream::default());
    let signal = Arc::clone(&stream);
    ctrlc::set_handler(move || signal.cancel())
        .map_err(|_| internal("Failed to install the cancellation handler"))?;
    let mut client = DaemonClient::connect(&paths)?;
    subscribe(&mut client, args.since)?;
    let reader = Arc::clone(&stream);
    // A blocked native read cannot be joined on cancellation. This command owns
    // the process and exiting closes the connection even when the peer is idle.
    thread::Builder::new()
        .name("events".into())
        .spawn(move || reader.read(client))
        .map_err(|_| internal("Failed to start the event reader"))?;

    let mut acknowledged = false;
    let mut remaining = args.limit;
    let mut stdout = io::stdout().lock();
    while let Some(item) = stream.next() {
        let record = match item? {
            FrameRead::CleanEof if acknowledged => break,
            FrameRead::Frame(SubscribeFrame::Subscribed { protocol_version })
                if !acknowledged && protocol_version == MAX_PROTOCOL_VERSION =>
            {
                acknowledged = true;
                continue;
            }
            FrameRead::Frame(SubscribeFrame::Unsupported { min, max, .. }) if !acknowledged => {
                return Err(MidwayError::new(
                    ErrorCode::UnsupportedProtocol,
                    format!(
                        "Daemon supports IPC versions {min} through {max}, requested {MAX_PROTOCOL_VERSION}"
                    ),
                ));
            }
            FrameRead::Frame(SubscribeFrame::Event { seq, name, detail }) if acknowledged => {
                Record::Event {
                    seq,
                    name,
                    detail: RedactedString::new(detail),
                }
            }
            FrameRead::Frame(SubscribeFrame::Lagged { missed, next_seq }) if acknowledged => {
                Record::Lagged { missed, next_seq }
            }
            _ => return Err(malformed()),
        };
        let line = record.render(json)?;
        if let Err(err) = writeln!(stdout, "{line}").and_then(|()| stdout.flush()) {
            if err.kind() == io::ErrorKind::BrokenPipe {
                break;
            }
            return Err(internal("Failed to write event output"));
        }
        if let Some(left) = &mut remaining {
            *left -= 1;
            if *left == 0 {
                break;
            }
        }
    }
    Ok(CommandOutput::Rendered)
}

impl Record {
    fn render(&self, json: bool) -> Result<String, MidwayError> {
        if json {
            return serde_json::to_string(&Envelope::ok(self))
                .map_err(|_| internal("Failed to serialize an event"));
        }
        Ok(match self {
            Self::Event { seq, name, detail } => {
                let name = name.replace('\r', "\\r").replace('\n', "\\n");
                format!("{seq} {name} {detail}")
            }
            Self::Lagged { missed, next_seq } => {
                format!("lagged missed={missed} next_seq={next_seq}")
            }
        })
    }
}

// A one-slot queue bounds memory even when stdout is slower than the daemon.
#[derive(Default)]
struct Stream {
    state: Mutex<StreamWakeState>,
    changed: Condvar,
}

#[derive(Default)]
struct StreamWakeState {
    cancelled: bool,
    pending: Option<Result<FrameRead, MidwayError>>,
}

impl Stream {
    fn cancel(&self) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .cancelled = true;
        self.changed.notify_all();
    }

    fn read(&self, mut client: DaemonClient) {
        loop {
            let item = decode_next_frame(&mut client);
            let terminal = !matches!(item, Ok(FrameRead::Frame(_)));
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let mut state = self
                .changed
                .wait_while(state, |s| !s.cancelled && s.pending.is_some())
                .unwrap_or_else(PoisonError::into_inner);
            if state.cancelled {
                return;
            }
            state.pending = Some(item);
            self.changed.notify_all();
            if terminal {
                return;
            }
        }
    }

    fn next(&self) -> Option<Result<FrameRead, MidwayError>> {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let mut state = self
            .changed
            .wait_while(state, |s| !s.cancelled && s.pending.is_none())
            .unwrap_or_else(PoisonError::into_inner);
        if state.cancelled {
            return None;
        }
        let item = state.pending.take();
        self.changed.notify_all();
        item
    }
}

fn subscribe(client: &mut DaemonClient, since: Option<u64>) -> Result<(), MidwayError> {
    let request = WireEnvelope {
        schema_version: SCHEMA_VERSION,
        request_id: REQUEST_ID,
        payload: DaemonRequest::SubscribeEvents {
            version: MAX_PROTOCOL_VERSION,
            since,
        },
    };
    let mut frame = vec![0; 4];
    serde_json::to_writer(&mut frame, &request)
        .map_err(|_| internal("Failed to encode subscription"))?;
    let size = frame.len() - 4;
    check_size(size)?;
    frame[..4].copy_from_slice(&(size as u32).to_be_bytes());
    client.write_bytes(&frame)?;
    Ok(())
}

fn decode_next_frame<R: Read>(reader: &mut R) -> Result<FrameRead, MidwayError> {
    let mut header = [0; 4];
    loop {
        match reader.read(&mut header[..1]) {
            Ok(0) => return Ok(FrameRead::CleanEof),
            Ok(_) => break,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(internal("Failed to read event header")),
        }
    }
    reader.read_exact(&mut header[1..]).map_err(read_error)?;
    let size = u32::from_be_bytes(header) as usize;
    check_size(size)?;
    let mut payload = vec![0; size];
    reader.read_exact(&mut payload).map_err(read_error)?;
    let text = std::str::from_utf8(&payload).map_err(|_| malformed())?;
    check_depth(text)?;
    let mut decoder = serde_json::Deserializer::from_str(text);
    let reply =
        WireReplyEnvelope::<SubscribeFrame>::deserialize(&mut decoder).map_err(|_| malformed())?;
    decoder.end().map_err(|_| malformed())?;
    if reply.schema_version != SCHEMA_VERSION || reply.request_id != REQUEST_ID {
        return Err(malformed());
    }
    Ok(FrameRead::Frame(reply.payload))
}

fn check_depth(text: &str) -> Result<(), MidwayError> {
    let mut depth: usize = 0;
    let mut quoted = false;
    let mut bytes = text.bytes();
    while let Some(byte) = bytes.next() {
        match byte {
            b'\\' if quoted => {
                bytes.next();
            }
            b'"' => quoted = !quoted,
            b'[' | b'{' if !quoted => {
                depth += 1;
                if depth > MAX_JSON_DEPTH {
                    return Err(MidwayError::new(
                        ErrorCode::NestingTooDeep,
                        "Event frame exceeds JSON nesting limit",
                    ));
                }
            }
            b']' | b'}' if !quoted => {
                depth = depth.checked_sub(1).ok_or_else(malformed)?;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn check_size(size: usize) -> Result<(), MidwayError> {
    if size > MAX_FRAME_BYTES {
        return Err(MidwayError::new(
            ErrorCode::FrameTooLarge,
            "Event frame exceeds 1 MiB",
        ));
    }
    Ok(())
}

fn read_error(err: io::Error) -> MidwayError {
    if err.kind() == io::ErrorKind::UnexpectedEof {
        malformed()
    } else {
        internal("Failed to read event frame")
    }
}

fn malformed() -> MidwayError {
    MidwayError::new(ErrorCode::MalformedFrame, "Invalid event stream frame")
}

fn internal(message: &'static str) -> MidwayError {
    MidwayError::new(ErrorCode::Internal, message)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn framed(payload: &str) -> Cursor<Vec<u8>> {
        let mut bytes = Vec::with_capacity(4 + payload.len());
        bytes.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        bytes.extend_from_slice(payload.as_bytes());
        Cursor::new(bytes)
    }

    #[test]
    fn trailing_deep_nesting_reports_malformed_frame() {
        let envelope = concat!(
            r#"{"schema_version":"1","request_id":"cli-events","payload":"#,
            r#"{"kind":"Subscribed","protocol_version":1}}"#
        );
        let suffix = "[".repeat(MAX_JSON_DEPTH + 1) + &"]".repeat(MAX_JSON_DEPTH + 1);
        let mut reader = framed(&(envelope.to_owned() + &suffix));
        let err = match decode_next_frame(&mut reader) {
            Err(err) => err,
            Ok(_) => panic!("expected trailing bytes error"),
        };
        assert_eq!(err.details().code, ErrorCode::MalformedFrame.entry().code);
        assert_ne!(err.details().code, ErrorCode::NestingTooDeep.entry().code);
    }

    #[test]
    fn primary_deep_nesting_reports_nesting_too_deep() {
        let open = "[".repeat(MAX_JSON_DEPTH);
        let close = "]".repeat(MAX_JSON_DEPTH);
        let payload = format!(
            r#"{{"schema_version":"1","request_id":"cli-events","payload":{open}1{close}}}"#
        );
        let mut reader = framed(&payload);
        let err = match decode_next_frame(&mut reader) {
            Err(err) => err,
            Ok(_) => panic!("expected nesting depth error"),
        };
        assert_eq!(err.details().code, ErrorCode::NestingTooDeep.entry().code);
    }
}
