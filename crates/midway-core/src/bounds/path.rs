//! Lexical confinement of archive entry paths and link targets.

use super::BoundsError;

/// Checks that an archive entry path and its link target stay inside the destination.
///
/// Both are held to the same rules on every platform, with `/` and `\` treated as
/// separators. The check never touches the filesystem, so it cannot detect links
/// that already exist in the destination. Any `..` segment is rejected, even one
/// that would resolve inside the destination.
pub fn check_archive_entry_path(
    entry_path: &str,
    link_target: Option<&str>,
) -> Result<(), BoundsError> {
    if is_confined(entry_path) && link_target.is_none_or(is_confined) {
        Ok(())
    } else {
        Err(BoundsError::ArchivePathEscaped)
    }
}

fn is_confined(path: &str) -> bool {
    // A leading separator also covers UNC and device prefixes such as `\\server` and `\\?\`.
    if path.contains('\0') || path.starts_with(['/', '\\']) || has_drive_prefix(path) {
        return false;
    }

    let mut has_normal_segment = false;
    for segment in path.split(['/', '\\']) {
        match segment {
            ".." => return false,
            "" | "." => {}
            _ => has_normal_segment = true,
        }
    }
    // Also rejects the empty path, which has no normal segment.
    has_normal_segment
}

fn has_drive_prefix(path: &str) -> bool {
    matches!(path.as_bytes(), [drive, b':', ..] if drive.is_ascii_alphabetic())
}
