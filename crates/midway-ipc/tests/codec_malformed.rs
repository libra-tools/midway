use std::io::Cursor;

use midway_core::{ErrorCategory, ErrorCode, MidwayError};
use midway_ipc::{IpcCodecError, IpcRequest, decode_frame};

const HELLO: &[u8] =
    br#"{"schema_version":"1","request_id":"req-envelope","payload":{"kind":"Hello","version":1}}"#;

fn prefixed(body: &[u8]) -> Vec<u8> {
    let len = u32::try_from(body.len()).unwrap_or(u32::MAX);
    let mut frame = len.to_be_bytes().to_vec();
    frame.extend_from_slice(body);
    frame
}

fn decode_error(frame: &[u8]) -> IpcCodecError {
    decode_frame::<_, IpcRequest>(&mut Cursor::new(frame)).unwrap_err()
}

fn assert_malformed(error: IpcCodecError) {
    let public = MidwayError::from(error);
    let details = public.details();
    assert_eq!(details.code, "MW-IPC-004");
    assert_eq!(details.category, ErrorCategory::Ipc);
    assert_eq!(details.exit_code, 20);
    assert!(!details.retryable);
    assert_eq!(
        details.message,
        ErrorCode::MalformedFrame.entry().description
    );
    assert!(details.hint.is_none());
    assert!(!public.to_string().contains("private-marker"));
}

#[test]
fn truncated() {
    let at_limit = 1_048_576u32.to_be_bytes();
    for frame in [&[][..], &[0, 0, 0], b"\0\0\0\x04abc", &at_limit] {
        let error = decode_error(frame);
        assert!(matches!(error, IpcCodecError::Truncated));
        assert_malformed(error);
    }
}

#[test]
fn invalid_utf8() {
    for body in [&[0xff][..], &[0xc3, 0x28]] {
        let error = decode_error(&prefixed(body));
        assert!(matches!(error, IpcCodecError::InvalidUtf8));
        assert_malformed(error);
    }
}

#[test]
fn invalid_json() {
    for body in [&b"{"[..], b"null", b"[]", b"]"] {
        let error = decode_error(&prefixed(body));
        assert!(matches!(error, IpcCodecError::InvalidJson));
        assert_malformed(error);
    }
}

#[test]
fn unknown_schema() -> Result<(), IpcCodecError> {
    let unknown =
        br#"{"schema_version":"2","request_id":"private-marker","payload":{"kind":"Hello","version":1}}"#;
    let error = decode_error(&prefixed(unknown));
    assert!(matches!(error, IpcCodecError::UnknownSchema));
    assert_malformed(error);

    let future =
        br#"{"schema_version":"1","request_id":"req-future","payload":{"kind":"Hello","version":99}}"#;
    let decoded = decode_frame::<_, IpcRequest>(&mut Cursor::new(prefixed(future)))?;
    assert_eq!(decoded.payload, IpcRequest::Hello { version: 99 });
    Ok(())
}

#[test]
fn trailing_bytes() -> Result<(), IpcCodecError> {
    for suffix in [&b"XYZ"[..], b"]", &[b'['; 33]] {
        let error = decode_error(&prefixed(&[HELLO, suffix].concat()));
        assert!(matches!(error, IpcCodecError::TrailingBytes), "{error:?}");
        assert_malformed(error);
    }

    let frame = prefixed(&[HELLO, b" \n"].concat());
    let decoded = decode_frame::<_, IpcRequest>(&mut Cursor::new(frame))?;
    assert_eq!(decoded.payload, IpcRequest::Hello { version: 1 });
    Ok(())
}
