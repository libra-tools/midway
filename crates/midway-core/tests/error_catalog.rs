use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use midway_core::error::catalog::lookup_error_code;
use midway_core::telemetry::{init_tracing, init_tracing_with_writer, redacted_field};
use midway_core::{
    ERROR_CATALOG, ErrorCode, MidwayError, PathsError, REDACTED_MARKER, RedactedString,
};

const SECRET: &str = "super-secret-token-123";

#[test]
fn unique() {
    let mut codes = BTreeSet::new();
    for entry in ERROR_CATALOG {
        let parts: Vec<_> = entry.code.split('-').collect();
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0], "MW");
        assert!(matches!(
            parts[1],
            "CORE" | "CFG" | "CLI" | "IPC" | "RT" | "BND" | "LED"
        ));
        assert_eq!(parts[2].len(), 3);
        assert!(parts[2].bytes().all(|b| b.is_ascii_digit()));
        assert!(codes.insert(entry.code), "duplicate {}", entry.code);
        assert_eq!(lookup_error_code(entry.code), Some(entry));
    }
    assert!(lookup_error_code("MW-IPC-000").is_none());
}

#[test]
fn exact() {
    let expected = BTreeSet::from([
        "MW-CORE-001",
        "MW-CFG-001",
        "MW-CFG-002",
        "MW-CLI-001",
        "MW-IPC-001",
        "MW-IPC-002",
        "MW-IPC-003",
        "MW-IPC-004",
        "MW-IPC-005",
        "MW-IPC-006",
        "MW-RT-001",
        "MW-RT-002",
        "MW-RT-003",
        "MW-RT-004",
        "MW-RT-005",
        "MW-RT-006",
        "MW-RT-007",
        "MW-RT-008",
        "MW-RT-009",
        "MW-RT-010",
        "MW-RT-011",
        "MW-RT-012",
        "MW-BND-001",
        "MW-BND-002",
        "MW-BND-003",
        "MW-LED-001",
        "MW-LED-002",
    ]);
    let catalog: BTreeSet<_> = ERROR_CATALOG.iter().map(|entry| entry.code).collect();
    assert_eq!(catalog, expected);

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/error-codes.md");
    let markdown = std::fs::read_to_string(path).unwrap();
    let mut documented = BTreeSet::new();
    for row in markdown
        .lines()
        .filter(|line| line.starts_with('|'))
        .skip(2)
    {
        let fields: Vec<_> = row.trim_matches('|').split('|').map(str::trim).collect();
        assert_eq!(fields.len(), 5, "{row}");
        let code = fields[0];
        assert!(
            documented.insert(code),
            "duplicate documentation row for {code}"
        );
        let entry = lookup_error_code(code).unwrap();
        assert_eq!(fields[1], format!("{:?}", entry.category));
        assert_eq!(fields[2], entry.exit_code.to_string());
        assert_eq!(fields[3], if entry.retryable { "是" } else { "否" });
    }
    assert_eq!(documented, catalog);
}

#[test]
fn display() {
    let output = RedactedString::new(SECRET).to_string();
    assert_eq!(output, "[REDACTED]");
    assert!(!output.contains(SECRET));

    let error =
        MidwayError::redacted_message(ErrorCode::InvalidConfig, "bad αβγ!", &["αβ", "βγ", ""])
            .with_hint("Check the configuration");
    assert_eq!(error.details().message, "bad [REDACTED]!");
    assert_eq!(
        error.details().hint.as_deref(),
        Some("Check the configuration")
    );
    assert_eq!(error.to_string(), "MW-CFG-001: bad [REDACTED]!");
}

#[test]
fn debug() {
    let output = format!("{:?}", RedactedString::new(SECRET));
    assert_eq!(output, "[REDACTED]");
    assert!(!output.contains(SECRET));

    let error = MidwayError::from(PathsError::InvalidEnvValue {
        var: "TEST",
        value: SECRET.into(),
    });
    assert_eq!(error.details().code, "MW-CFG-001");
    assert!(!format!("{error:?}").contains(SECRET));
    let error = MidwayError::from(PathsError::OutsideIsolationRoot {
        target: SECRET.into(),
        home: "/".into(),
    });
    assert_eq!(error.details().code, "MW-CFG-002");
    assert!(!format!("{error:?}").contains(SECRET));
}

#[test]
fn serialize() {
    let output = serde_json::to_string(&RedactedString::new(SECRET)).unwrap();
    assert_eq!(output, r#""[REDACTED]""#);
    assert!(!output.contains(SECRET));
    let decoded: RedactedString = serde_json::from_value(serde_json::json!(SECRET)).unwrap();
    assert_eq!(decoded.expose_secret(), SECRET);
}

#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

impl Write for LogBuffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn trace() {
    let buffer = LogBuffer::default();
    let writer = buffer.clone();
    init_tracing_with_writer(move || writer.clone());
    init_tracing();
    let secret = RedactedString::new(SECRET);
    tracing::info!(value = %secret, "display field");
    tracing::info!(value = ?secret, "debug field");
    let output = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
    for event in ["display field", "debug field"] {
        assert!(
            output
                .lines()
                .any(|line| line.contains(event) && line.contains("[REDACTED]"))
        );
    }
    assert!(!output.contains(SECRET));
    assert_eq!(redacted_field(&secret), REDACTED_MARKER);
}
