//! Four-byte big-endian length prefix and a UTF-8 JSON envelope.

use std::io::{ErrorKind, Read};

use midway_core::{ErrorCode, MidwayError, SCHEMA_VERSION};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Maximum JSON payload size, in bytes. The four-byte length prefix is extra.
pub const MAX_FRAME_BYTES: usize = 1_048_576;

/// Maximum JSON container depth. Depth 33 and above is rejected before serde.
pub const MAX_JSON_DEPTH: usize = 32;

/// Typed IPC request carried in a v1 envelope.
///
/// `version` is the protocol version from ADR-FB-03. The codec round-trips every
/// `u32`. Dispatch owns the supported range `[1, 1]` and `MW-IPC-001`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum IpcRequest {
    /// Greeting that carries the requested protocol version.
    Hello {
        /// Requested protocol version.
        version: u32,
    },
    /// Readiness query that carries the requested protocol version.
    Status {
        /// Requested protocol version.
        version: u32,
    },
    /// Event subscription that carries the requested protocol version.
    SubscribeEvents {
        /// Requested protocol version.
        version: u32,
    },
}

/// Length-delimited control-plane envelope.
///
/// Field order is the frozen wire order: `schema_version`, `request_id`, `payload`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IpcEnvelope<T> {
    /// Envelope schema. Only [`SCHEMA_VERSION`] (`"1"`) is accepted.
    pub schema_version: String,
    /// Caller-chosen request identifier, preserved exactly.
    pub request_id: String,
    /// Typed IPC payload.
    pub payload: T,
}

/// Typed IpcCodec error returned by the v1 frame codec.
#[derive(Debug, thiserror::Error)]
pub enum IpcCodecError {
    /// Declared payload length is greater than [`MAX_FRAME_BYTES`].
    #[error("IPC frame exceeds 1 MiB")]
    FrameTooLarge,
    /// JSON container depth is greater than [`MAX_JSON_DEPTH`].
    #[error("IPC JSON nesting depth exceeds limit")]
    NestingTooDeep,
    /// The reader ended before a full header or a full declared payload.
    #[error("truncated IPC frame")]
    Truncated,
    /// The declared payload is not UTF-8.
    #[error("IPC frame is not valid UTF-8")]
    InvalidUtf8,
    /// The payload is UTF-8 but not one JSON value of the envelope shape.
    #[error("IPC frame is not valid JSON")]
    InvalidJson,
    /// `schema_version` is a string other than `"1"`.
    #[error("unknown IPC envelope schema")]
    UnknownSchema,
    /// Non-whitespace bytes follow the JSON value inside the declared payload.
    #[error("trailing bytes in IPC frame")]
    TrailingBytes,
    /// The reader failed for a reason other than unexpected end of input.
    #[error("IPC frame read failed")]
    Io(#[source] std::io::Error),
}

impl From<IpcCodecError> for MidwayError {
    fn from(error: IpcCodecError) -> Self {
        let code = match error {
            IpcCodecError::FrameTooLarge => ErrorCode::FrameTooLarge,
            IpcCodecError::NestingTooDeep => ErrorCode::NestingTooDeep,
            IpcCodecError::Io(_) => ErrorCode::Internal,
            IpcCodecError::Truncated
            | IpcCodecError::InvalidUtf8
            | IpcCodecError::InvalidJson
            | IpcCodecError::UnknownSchema
            | IpcCodecError::TrailingBytes => ErrorCode::MalformedFrame,
        };
        MidwayError::new(code, code.entry().description)
    }
}

/// Encodes one envelope as a big-endian length prefix plus compact JSON.
pub fn encode_frame<T: Serialize>(envelope: &IpcEnvelope<T>) -> Result<Vec<u8>, IpcCodecError> {
    if envelope.schema_version != SCHEMA_VERSION {
        return Err(IpcCodecError::UnknownSchema);
    }
    let json = serde_json::to_vec(envelope).map_err(|_| IpcCodecError::InvalidJson)?;
    if json.len() > MAX_FRAME_BYTES {
        return Err(IpcCodecError::FrameTooLarge);
    }
    let len = u32::try_from(json.len()).map_err(|_| IpcCodecError::FrameTooLarge)?;
    let mut frame = Vec::with_capacity(4 + json.len());
    frame.extend_from_slice(&len.to_be_bytes());
    frame.extend_from_slice(&json);
    Ok(frame)
}

/// Decodes one frame, allocating the payload buffer only after the length check.
pub fn decode_frame<R, T>(reader: &mut R) -> Result<IpcEnvelope<T>, IpcCodecError>
where
    R: Read,
    T: DeserializeOwned,
{
    decode_frame_from_reader_with_alloc(reader, |len| Ok(vec![0u8; len]))
}

/// Decodes one frame, calling `alloc_payload` only when the declared length is in range.
///
/// `alloc_payload` must return a buffer whose length is exactly the declared payload
/// size. An over-limit header returns [`IpcCodecError::FrameTooLarge`] without calling it.
pub fn decode_frame_from_reader_with_alloc<R, T, F>(
    reader: &mut R,
    alloc_payload: F,
) -> Result<IpcEnvelope<T>, IpcCodecError>
where
    R: Read,
    T: DeserializeOwned,
    F: FnOnce(usize) -> Result<Vec<u8>, IpcCodecError>,
{
    let mut header = [0u8; 4];
    reader.read_exact(&mut header).map_err(map_read)?;
    let declared = u32::from_be_bytes(header);
    let max_bytes = match u64::try_from(MAX_FRAME_BYTES) {
        Ok(max) => max,
        Err(_) => return Err(IpcCodecError::FrameTooLarge),
    };
    if u64::from(declared) > max_bytes {
        return Err(IpcCodecError::FrameTooLarge);
    }
    let len = usize::try_from(declared).map_err(|_| IpcCodecError::FrameTooLarge)?;
    let mut buffer = alloc_payload(len)?;
    if buffer.len() != len {
        return Err(IpcCodecError::Io(std::io::Error::new(
            ErrorKind::InvalidInput,
            "payload buffer length does not match the declared frame length",
        )));
    }
    reader.read_exact(&mut buffer).map_err(map_read)?;
    let text = std::str::from_utf8(&buffer).map_err(|_| IpcCodecError::InvalidUtf8)?;
    ensure_json_depth(text)?;
    let mut deserializer = serde_json::Deserializer::from_str(text);
    let envelope =
        IpcEnvelope::<T>::deserialize(&mut deserializer).map_err(|_| IpcCodecError::InvalidJson)?;
    deserializer
        .end()
        .map_err(|_| IpcCodecError::TrailingBytes)?;
    if envelope.schema_version != SCHEMA_VERSION {
        return Err(IpcCodecError::UnknownSchema);
    }
    Ok(envelope)
}

fn map_read(error: std::io::Error) -> IpcCodecError {
    if error.kind() == ErrorKind::UnexpectedEof {
        IpcCodecError::Truncated
    } else {
        IpcCodecError::Io(error)
    }
}

/// Counts `{` and `[` outside strings. Rejects depth above [`MAX_JSON_DEPTH`]
/// before `serde_json` applies its own recursion limit of 128.
fn ensure_json_depth(input: &str) -> Result<(), IpcCodecError> {
    let bytes = input.as_bytes();
    let mut index = 0;
    let mut depth: usize = 0;
    let mut in_string = false;
    let mut escape = false;
    while index < bytes.len() {
        let byte = bytes[index];
        index += 1;
        if in_string {
            if escape {
                escape = false;
                continue;
            }
            match byte {
                b'\\' => escape = true,
                b'"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'{' | b'[' => {
                depth += 1;
                if depth > MAX_JSON_DEPTH {
                    return Err(IpcCodecError::NestingTooDeep);
                }
            }
            b'}' | b']' => {
                if depth == 0 {
                    return Err(IpcCodecError::InvalidJson);
                }
                depth -= 1;
                // The envelope ends here. Deserializer::end checks its suffix.
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
    }
    Ok(())
}
