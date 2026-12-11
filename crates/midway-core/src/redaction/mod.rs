//! Explicit access to secret values and safe output formatting.

use std::fmt;

use serde::{Deserialize, Serialize, Serializer};

pub const REDACTED_MARKER: &str = "[REDACTED]";

#[derive(Deserialize)]
#[serde(transparent)]
pub struct RedactedString(String);

impl RedactedString {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose_secret(&self) -> &str {
        &self.0
    }
}

impl From<String> for RedactedString {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<&str> for RedactedString {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl fmt::Display for RedactedString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(REDACTED_MARKER)
    }
}

impl fmt::Debug for RedactedString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(REDACTED_MARKER)
    }
}

impl Serialize for RedactedString {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(REDACTED_MARKER)
    }
}

/// Replaces literal secret occurrences, including overlapping matches. Empty secrets are ignored.
pub fn sanitize_secret_text(text: &str, secrets: &[&str]) -> String {
    let mut output = String::with_capacity(text.len());
    let mut redacted_until = 0;
    for (offset, ch) in text.char_indices() {
        let match_len = secrets
            .iter()
            .filter(|secret| text[offset..].starts_with(**secret))
            .map(|secret| secret.len())
            .max()
            .unwrap_or(0);
        if match_len > 0 {
            if offset >= redacted_until {
                output.push_str(REDACTED_MARKER);
            }
            redacted_until = redacted_until.max(offset + match_len);
        } else if offset >= redacted_until {
            output.push(ch);
        }
    }
    output
}
