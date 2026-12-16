//! Document size and nesting budgets checked before any parser sees the input.

use super::BoundsError;

/// Maximum document length in bytes (1 MiB).
pub const MAX_DOCUMENT_BYTES: usize = 1_048_576;
/// Maximum nesting depth, counted separately for brackets and for indentation.
pub const MAX_DOCUMENT_DEPTH: usize = 32;

/// Checks the length and nesting depth of a document in one linear scan.
///
/// Depth is the number of open `{` and `[`, or the leading spaces of a line divided
/// by two. A tab in the indentation is rejected. Double-quoted strings, including
/// backslash escapes and line breaks inside them, do not count towards either depth.
///
/// This is not a parser: comments and single quotes have no special meaning, so a
/// `"` inside them still opens a string. Bracket kinds are not matched to each other,
/// and unbalanced input is accepted.
pub fn check_document_budget(input: &str) -> Result<(), BoundsError> {
    if input.len() > MAX_DOCUMENT_BYTES {
        return Err(BoundsError::DocumentBudgetExceeded);
    }

    let mut in_string = false;
    let mut escaped = false;
    let mut depth: usize = 0;
    let mut at_line_start = true;
    let mut leading_spaces: usize = 0;

    // Every byte compared here is ASCII, so it never matches part of a multi-byte character.
    for &byte in input.as_bytes() {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }

        if at_line_start {
            match byte {
                b' ' => {
                    leading_spaces += 1;
                    if leading_spaces / 2 > MAX_DOCUMENT_DEPTH {
                        return Err(BoundsError::DocumentBudgetExceeded);
                    }
                    continue;
                }
                b'\t' => return Err(BoundsError::DocumentBudgetExceeded),
                b'\r' => continue,
                b'\n' => {
                    leading_spaces = 0;
                    continue;
                }
                // The first byte of content may itself be a quote or a bracket.
                _ => at_line_start = false,
            }
        }

        match byte {
            b'"' => in_string = true,
            b'{' | b'[' => {
                depth += 1;
                if depth > MAX_DOCUMENT_DEPTH {
                    return Err(BoundsError::DocumentBudgetExceeded);
                }
            }
            b'}' | b']' => depth = depth.saturating_sub(1),
            b'\n' => {
                at_line_start = true;
                leading_spaces = 0;
            }
            _ => {}
        }
    }

    Ok(())
}
