use std::env;
use std::path::PathBuf;
use std::sync::Mutex;

use midway_core::bounds::check_archive_entry_path;
use midway_core::{BoundsError, MidwayError};
use tempfile::TempDir;

// The checker takes no destination, so run it in the scratch directory to catch relative writes.
static CWD_LOCK: Mutex<()> = Mutex::new(());

struct RestoreCwd(PathBuf);

impl Drop for RestoreCwd {
    fn drop(&mut self) {
        env::set_current_dir(&self.0).expect("restore working directory");
    }
}

#[track_caller]
fn check_without_writes(entry: &str, target: Option<&str>) -> Result<(), BoundsError> {
    let _lock = CWD_LOCK.lock().expect("lock working directory");
    let scratch = TempDir::new().expect("create scratch directory");
    let _restore = RestoreCwd(env::current_dir().expect("get working directory"));
    env::set_current_dir(scratch.path()).expect("enter scratch directory");
    let is_empty = || {
        scratch
            .path()
            .read_dir()
            .expect("read scratch directory")
            .next()
            .is_none()
    };
    assert!(is_empty());
    let result = check_archive_entry_path(entry, target);
    assert!(is_empty(), "unexpected write for {entry:?}, {target:?}");
    result
}

#[track_caller]
fn assert_path_escaped(entry: &str, target: Option<&str>) {
    let err = check_without_writes(entry, target).expect_err("path must be rejected");
    assert_eq!(err, BoundsError::ArchivePathEscaped);
    assert_eq!(MidwayError::from(err).details().code, "MW-BND-002");
}

#[test]
fn relative_path_inside_dest_returns_ok_and_creates_no_files() {
    assert_eq!(check_without_writes("a/b", None), Ok(()));
}

#[test]
fn parent_dir_traversal_returns_mw_bnd_002_and_creates_no_files() {
    assert_path_escaped("../x", None);
}

#[test]
fn absolute_path_returns_mw_bnd_002_and_creates_no_files() {
    assert_path_escaped("/etc/passwd", None);
    assert_path_escaped("C:\\windows\\system32", None);
}

#[test]
fn escaping_link_target_returns_mw_bnd_002_and_creates_no_files() {
    assert_path_escaped("a/link", Some("/etc/passwd"));
    assert_path_escaped("a/link", Some("../outside"));
}
