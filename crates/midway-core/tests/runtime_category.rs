use midway_core::{Envelope, ErrorCategory, ErrorCode, MidwayError};

#[test]
fn runtime_category() {
    let entry = ErrorCode::CapabilityUndeclared.entry();
    assert_eq!(entry.code, "MW-RT-001");
    assert_eq!(entry.category, ErrorCategory::Runtime);
    assert_eq!(entry.exit_code, 30);
    assert!(!entry.retryable);

    let err = MidwayError::new(
        ErrorCode::CapabilityUndeclared,
        "Requested runtime capability is not declared",
    );
    assert_eq!(err.details().exit_code, 30);
    assert!(!err.details().retryable);

    let envelope = Envelope::<()>::err(&err);
    let payload = envelope.error.expect("error envelope");
    assert_eq!(payload.code, "MW-RT-001");
    assert_eq!(payload.category, "Runtime");
    assert!(!payload.retryable);
}
