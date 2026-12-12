#![cfg(unix)]

use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::path::{Path, PathBuf};

use midway_core::{MidwayError, MidwayPaths};
use midway_daemon::transport::TransportError;
#[cfg(target_os = "macos")]
use midway_daemon::transport::unix::native_peer_identity;
use midway_daemon::transport::unix::{UdsListener, UdsStream};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use midway_daemon::transport::unix::{authenticate_peer, authorize_identity, current_identity};
use tempfile::TempDir;

fn paths(root: &Path, id: &str) -> MidwayPaths {
    MidwayPaths::isolated_for_test(root, id).expect("construct isolated UDS paths")
}

fn assert_transport_code<T>(result: Result<T, TransportError>, expected: &str) {
    match result {
        Ok(_) => panic!("expected transport error with code {expected}"),
        Err(error) => {
            let public = MidwayError::from(error);
            assert_eq!(public.details().code, expected);
            assert!(!public.details().message.contains('/'));
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn assert_socket_mode(listener: &UdsListener) {
    let metadata = fs::symlink_metadata(listener.path()).expect("inspect socket metadata");
    assert!(metadata.file_type().is_socket());
    assert_eq!(metadata.permissions().mode() & 0o777, 0o600);

    let parent = listener.path().parent().expect("socket parent");
    let parent_metadata = fs::symlink_metadata(parent).expect("inspect parent metadata");
    assert!(parent_metadata.is_dir());
    assert_eq!(parent_metadata.permissions().mode() & 0o777, 0o700);
}

#[cfg(target_os = "macos")]
#[test]
fn mac_mode() {
    let temp = TempDir::new().expect("create macOS mode test directory");
    let paths = paths(&temp.path().join("home"), "fb06-mac-mode");
    let listener = UdsListener::bind(&paths).expect("bind macOS UDS listener");
    assert_socket_mode(&listener);
    assert_transport_code(UdsListener::bind(&paths), "MW-IPC-005");
    assert_socket_mode(&listener);
}

#[cfg(target_os = "macos")]
#[test]
fn mac_same() {
    let temp = TempDir::new().expect("create macOS peer test directory");
    let paths = paths(&temp.path().join("home"), "fb06-mac-same");
    let listener = UdsListener::bind(&paths).expect("bind macOS UDS listener");
    let _client = UdsStream::connect(&paths).expect("connect same-user macOS client");
    let server = listener.accept().expect("accept authenticated macOS peer");
    let current = current_identity();
    assert_eq!(server.peer().uid, current.uid);
    assert_eq!(server.peer().gid, current.gid);
    assert_eq!(server.peer().pid, None);

    let verified = authenticate_peer(server.inner()).expect("re-query macOS peer credentials");
    assert_eq!(verified, current);
}

#[cfg(target_os = "macos")]
#[test]
fn mac_other() {
    let current = current_identity();
    let other_uid = midway_daemon::transport::unix::PeerIdentity {
        uid: current.uid ^ 1,
        ..current
    };
    assert_transport_code(authorize_identity(other_uid, current), "MW-IPC-005");

    let other_gid = midway_daemon::transport::unix::PeerIdentity {
        gid: current.gid ^ 1,
        ..current
    };
    assert_transport_code(authorize_identity(other_gid, current), "MW-IPC-005");
}

#[cfg(target_os = "macos")]
#[test]
fn mac_unknown() {
    assert_transport_code(native_peer_identity(-1), "MW-IPC-005");

    let current = current_identity();
    let malformed = midway_daemon::transport::unix::PeerIdentity {
        pid: Some(-1),
        ..current
    };
    assert_transport_code(authorize_identity(malformed, current), "MW-IPC-005");
}

#[cfg(target_os = "linux")]
#[test]
fn linux_mode() {
    let temp = TempDir::new().expect("create Linux mode test directory");
    let paths = paths(&temp.path().join("home"), "fb06-linux-mode");
    let listener = UdsListener::bind(&paths).expect("bind Linux UDS listener");
    assert_socket_mode(&listener);
    assert_transport_code(UdsListener::bind(&paths), "MW-IPC-005");
    assert_socket_mode(&listener);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_peer() {
    let temp = TempDir::new().expect("create Linux peer test directory");
    let paths = paths(&temp.path().join("home"), "fb06-linux-peer");
    let listener = UdsListener::bind(&paths).expect("bind Linux UDS listener");
    let _client = UdsStream::connect(&paths).expect("connect same-user Linux client");
    let server = listener.accept().expect("accept authenticated Linux peer");
    let current = current_identity();
    assert_eq!(server.peer().uid, current.uid);
    assert_eq!(server.peer().gid, current.gid);
    assert!(server.peer().pid.is_some_and(|pid| pid > 0));

    let verified = authenticate_peer(server.inner()).expect("re-query Linux peer credentials");
    assert_eq!(verified, *server.peer());

    let other_uid = midway_daemon::transport::unix::PeerIdentity {
        uid: current.uid ^ 1,
        ..current
    };
    assert_transport_code(authorize_identity(other_uid, current), "MW-IPC-005");
    let other_gid = midway_daemon::transport::unix::PeerIdentity {
        gid: current.gid ^ 1,
        ..current
    };
    assert_transport_code(authorize_identity(other_gid, current), "MW-IPC-005");
}

#[test]
fn long_path() {
    let temp = TempDir::new().expect("create long-path test directory");
    let mut paths = paths(&temp.path().join("home"), "fb06-long-path");
    paths.socket_path = paths.home.join("s".repeat(256));
    let socket_path = paths.socket_path.clone();
    assert_transport_code(UdsListener::bind(&paths), "MW-CFG-002");
    assert!(!socket_path.exists());
    assert!(!paths.home.exists(), "parent must not be created");

    paths.socket_path = paths.home.join(OsString::from_vec(b"bad\0socket".to_vec()));
    assert_transport_code(UdsListener::bind(&paths), "MW-CFG-002");
    assert!(!paths.home.exists(), "NUL must fail before parent creation");
}

#[test]
fn no_tcp() {
    let temp = TempDir::new().expect("create local-only test directory");
    let paths = paths(&temp.path().join("home"), "fb06-no-tcp");
    let listener = UdsListener::bind(&paths).expect("bind local UDS listener");
    let mut client = UdsStream::connect(&paths).expect("connect local UDS client");
    let mut server = listener.accept().expect("accept local UDS peer");
    client.write_all(b"ping").expect("write UDS request");
    let mut request = [0_u8; 4];
    server.read_exact(&mut request).expect("read UDS request");
    assert_eq!(&request, b"ping");
    server.write_all(b"pong").expect("write UDS response");
    let mut response = [0_u8; 4];
    client.read_exact(&mut response).expect("read UDS response");
    assert_eq!(&response, b"pong");
    let metadata = fs::symlink_metadata(listener.path()).expect("inspect local socket");
    assert!(metadata.file_type().is_socket());

    let crate_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for relative in [
        "src/lib.rs",
        "src/transport/mod.rs",
        "src/transport/unix.rs",
    ] {
        let source = fs::read_to_string(crate_root.join(relative)).expect("read transport source");
        for token in ["TcpListener", "AF_INET", "AF_INET6"] {
            assert!(
                !source.contains(token),
                "{relative} must not contain {token}"
            );
        }
    }
}
