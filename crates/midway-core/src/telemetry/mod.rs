//! Process-wide tracing setup and redacted structured fields.

use tracing_subscriber::fmt::MakeWriter;

use crate::redaction::{REDACTED_MARKER, RedactedString};

/// Installs stderr tracing if no global subscriber has been set.
pub fn init_tracing() {
    init_tracing_with_writer(std::io::stderr);
}

/// Uses the supplied writer for a newly installed global subscriber.
/// Repeated calls leave the existing subscriber in place.
pub fn init_tracing_with_writer<W>(writer: W)
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    let _ = tracing_subscriber::fmt().with_writer(writer).try_init();
}

pub fn redacted_field(_: &RedactedString) -> &'static str {
    REDACTED_MARKER
}
