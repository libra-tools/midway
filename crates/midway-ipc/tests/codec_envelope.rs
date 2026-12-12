use std::io::Cursor;

use midway_core::{ErrorCategory, ErrorCode, MidwayError, SCHEMA_VERSION};
use midway_ipc::{
    IpcCodecError, IpcEnvelope, IpcRequest, MAX_FRAME_BYTES, MAX_JSON_DEPTH, decode_frame,
    decode_frame_from_reader_with_alloc, encode_frame,
};

const ENVELOPE_JSON: &[u8] =
    br#"{"schema_version":"1","request_id":"req-envelope","payload":{"kind":"Hello","version":1}}"#;

fn hello_fixture() -> IpcEnvelope<IpcRequest> {
    IpcEnvelope {
        schema_version: SCHEMA_VERSION.to_owned(),
        request_id: "req-envelope".to_owned(),
        payload: IpcRequest::Hello { version: 1 },
    }
}

fn prefixed(body: &[u8]) -> Vec<u8> {
    let len = u32::try_from(body.len()).unwrap_or(u32::MAX);
    let mut frame = len.to_be_bytes().to_vec();
    frame.extend_from_slice(body);
    frame
}

fn assert_public(error: IpcCodecError, code: ErrorCode) {
    let public = MidwayError::from(error);
    let details = public.details();
    assert_eq!(details.code, code.entry().code);
    assert_eq!(details.category, ErrorCategory::Ipc);
    assert_eq!(details.exit_code, code.entry().exit_code);
    assert!(!details.retryable);
}

fn nested_arrays(depth: usize) -> Vec<u8> {
    let mut body = Vec::with_capacity(depth * 2 + 1);
    body.extend(std::iter::repeat_n(b'[', depth));
    body.push(b'1');
    body.extend(std::iter::repeat_n(b']', depth));
    body
}

fn quoted_brackets(count: usize) -> Vec<u8> {
    let mut body = Vec::with_capacity(count * 2 + 2);
    body.push(b'"');
    body.extend(std::iter::repeat_n(b'[', count));
    body.extend(std::iter::repeat_n(b']', count));
    body.push(b'"');
    body
}

fn assert_roundtrip(request_id: &str, payload: IpcRequest) -> Result<(), IpcCodecError> {
    let envelope = IpcEnvelope {
        schema_version: SCHEMA_VERSION.to_owned(),
        request_id: request_id.to_owned(),
        payload,
    };
    let bytes = encode_frame(&envelope)?;
    let mut cursor = Cursor::new(bytes);
    let decoded = decode_frame(&mut cursor)?;
    assert_eq!(decoded, envelope);
    let consumed = u64::try_from(cursor.get_ref().len()).unwrap_or(u64::MAX);
    assert_eq!(cursor.position(), consumed);
    Ok(())
}

#[test]
fn envelope() -> Result<(), IpcCodecError> {
    assert_eq!(ENVELOPE_JSON.len(), 89);
    let envelope = hello_fixture();
    let encoded = encode_frame(&envelope)?;
    let mut expected = vec![0x00, 0x00, 0x00, 0x59];
    expected.extend_from_slice(ENVELOPE_JSON);
    assert_eq!(encoded, expected);

    let mut cursor = Cursor::new(encoded);
    let decoded = decode_frame::<_, IpcRequest>(&mut cursor)?;
    assert_eq!(decoded, envelope);
    assert_eq!(cursor.position(), 93);

    let mut with_next_frame = expected;
    with_next_frame.extend_from_slice(b"XYZ");
    let mut streamed = Cursor::new(with_next_frame);
    let streamed_decoded = decode_frame::<_, IpcRequest>(&mut streamed)?;
    assert_eq!(streamed_decoded, envelope);
    assert_eq!(streamed.position(), 93);
    Ok(())
}

#[test]
fn bound_reject() {
    assert_eq!(MAX_FRAME_BYTES, 1_048_576);
    for declared in [1_048_577u32, u32::MAX] {
        let header = declared.to_be_bytes();
        let error = decode_frame::<_, IpcRequest>(&mut &header[..]).unwrap_err();
        assert!(matches!(error, IpcCodecError::FrameTooLarge));
        assert_public(error, ErrorCode::FrameTooLarge);
    }

    let exact_max = 1_048_576u32.to_be_bytes();
    let error = decode_frame::<_, IpcRequest>(&mut &exact_max[..]).unwrap_err();
    assert!(matches!(error, IpcCodecError::Truncated));
    assert_public(error, ErrorCode::MalformedFrame);
}

#[test]
fn bound_prealloc() -> Result<(), IpcCodecError> {
    for declared in [1_048_577u32, u32::MAX] {
        let mut payload_alloc_calls = 0usize;
        let header = declared.to_be_bytes();
        let error =
            decode_frame_from_reader_with_alloc::<_, IpcRequest, _>(&mut &header[..], |len| {
                payload_alloc_calls += 1;
                let _ = len;
                Ok(Vec::new())
            })
            .unwrap_err();
        assert_eq!(payload_alloc_calls, 0);
        assert!(matches!(error, IpcCodecError::FrameTooLarge));
        assert_public(error, ErrorCode::FrameTooLarge);
    }

    let mut payload_alloc_calls = 0usize;
    let mut allocated_len = 0usize;
    let frame = encode_frame(&hello_fixture())?;
    let decoded = decode_frame_from_reader_with_alloc(&mut Cursor::new(frame), |len| {
        payload_alloc_calls += 1;
        allocated_len = len;
        Ok(vec![0u8; len])
    })?;
    assert_eq!(payload_alloc_calls, 1);
    assert_eq!(allocated_len, 89);
    assert_eq!(decoded, hello_fixture());
    Ok(())
}

#[test]
fn depth() {
    assert_eq!(MAX_JSON_DEPTH, 32);

    for too_deep in [33usize, 129] {
        let frame = prefixed(&nested_arrays(too_deep));
        let error = decode_frame::<_, IpcRequest>(&mut Cursor::new(frame)).unwrap_err();
        assert!(matches!(error, IpcCodecError::NestingTooDeep));
        assert_public(error, ErrorCode::NestingTooDeep);
    }

    let at_limit = prefixed(&nested_arrays(32));
    let at_limit_error = decode_frame::<_, IpcRequest>(&mut Cursor::new(at_limit)).unwrap_err();
    assert!(matches!(at_limit_error, IpcCodecError::InvalidJson));
    assert_public(at_limit_error, ErrorCode::MalformedFrame);

    let quoted = prefixed(&quoted_brackets(33));
    let quoted_error = decode_frame::<_, IpcRequest>(&mut Cursor::new(quoted)).unwrap_err();
    assert!(matches!(quoted_error, IpcCodecError::InvalidJson));
    assert_public(quoted_error, ErrorCode::MalformedFrame);
}

#[test]
fn mac_roundtrip() -> Result<(), IpcCodecError> {
    assert_roundtrip("req-mac", IpcRequest::Hello { version: 1 })
}

#[test]
fn linux_roundtrip() -> Result<(), IpcCodecError> {
    assert_roundtrip("req-linux", IpcRequest::Status { version: 1 })
}

#[test]
fn windows_roundtrip() -> Result<(), IpcCodecError> {
    assert_roundtrip("req-windows", IpcRequest::SubscribeEvents { version: 1 })
}
