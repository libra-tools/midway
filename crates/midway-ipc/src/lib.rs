//! IPC frame codec for the Midway control plane.

mod codec;

pub use codec::{
    IpcCodecError, IpcEnvelope, IpcRequest, MAX_FRAME_BYTES, MAX_JSON_DEPTH, decode_frame,
    decode_frame_from_reader_with_alloc, encode_frame,
};
