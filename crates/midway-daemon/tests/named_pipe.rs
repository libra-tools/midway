#![cfg(windows)]

use std::ffi::{OsStr, c_void};
use std::io::{self, Read, Write};
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{FromRawHandle, OwnedHandle, RawHandle};
use std::path::PathBuf;
use std::ptr::{null, null_mut};

use midway_core::{MidwayError, MidwayPaths};
use midway_daemon::transport::TransportError;
use midway_daemon::transport::windows::{
    ACCESS_ALLOWED_ACE_TYPE, NamedPipeListener, NamedPipeStream, authorize_sid, current_user_sid,
    effective_rights, well_known_sid,
};
use tempfile::TempDir;
use windows_sys::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACL_SIZE_INFORMATION, AclSizeInformation, EqualSid, GetAce,
    GetAclInformation, WinAnonymousSid, WinWorldSid,
};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_ALL_ACCESS, OPEN_EXISTING};
use windows_sys::Win32::System::Pipes::{PIPE_SERVER_END, PIPE_TYPE_MESSAGE};

const LOCAL_PIPE_PREFIX: &str = r"\\.\pipe\";

fn fixture(id: &str) -> (TempDir, MidwayPaths) {
    let temp = TempDir::new().expect("create named pipe test directory");
    let unique = format!("fb16-{id}-{}", std::process::id());
    let paths = MidwayPaths::isolated_for_test(temp.path(), &unique)
        .expect("construct isolated named pipe paths");
    (temp, paths)
}

fn assert_transport_code<T>(result: Result<T, TransportError>, expected: &str) {
    match result {
        Ok(_) => panic!("expected transport error with code {expected}"),
        Err(error) => {
            let public = MidwayError::from(error);
            assert_eq!(public.details().code, expected);
        }
    }
}

fn raw_open(path: &str) -> Result<OwnedHandle, io::Error> {
    let wide = OsStr::new(path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let raw = unsafe {
        CreateFileW(
            wide.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            null(),
            OPEN_EXISTING,
            0,
            null_mut(),
        )
    };
    if raw == INVALID_HANDLE_VALUE || raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { OwnedHandle::from_raw_handle(raw as RawHandle) })
}

#[test]
fn owner() {
    let (_temp, paths) = fixture("owner");
    let listener = NamedPipeListener::create(&paths).expect("create owner-only pipe");
    let current = current_user_sid().expect("query current token user SID");
    let security = listener.inspect_security().expect("query live pipe owner");
    assert_ne!(
        unsafe { EqualSid(security.owner_sid(), current.as_psid()) },
        0
    );
    listener.verify_current_user().expect("verify live owner");
    authorize_sid(&current, &current).expect("authorize owner SID");
    assert_transport_code(NamedPipeListener::create(&paths), "MW-IPC-005");
}

#[test]
fn dacl() {
    let (_temp, paths) = fixture("dacl");
    let listener = NamedPipeListener::create(&paths).expect("create DACL test pipe");
    let current = current_user_sid().expect("query current token user SID");
    let security = listener.inspect_security().expect("query live pipe DACL");
    let mut information = ACL_SIZE_INFORMATION::default();
    let acl_result = unsafe {
        GetAclInformation(
            security.dacl(),
            (&raw mut information).cast::<c_void>(),
            size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        )
    };
    assert_ne!(
        acl_result,
        0,
        "GetAclInformation failed: {}",
        io::Error::last_os_error()
    );
    assert_eq!(information.AceCount, 1);

    let mut ace_pointer = null_mut::<c_void>();
    let ace_result = unsafe { GetAce(security.dacl(), 0, &raw mut ace_pointer) };
    assert_ne!(
        ace_result,
        0,
        "GetAce failed: {}",
        io::Error::last_os_error()
    );
    assert!(!ace_pointer.is_null());
    let ace = unsafe { &*ace_pointer.cast::<ACCESS_ALLOWED_ACE>() };
    let ace_sid = (&raw const ace.SidStart).cast_mut().cast::<c_void>();
    assert_eq!(ace.Header.AceType, ACCESS_ALLOWED_ACE_TYPE);
    assert_eq!(ace.Header.AceFlags, 0);
    assert_eq!(ace.Mask, FILE_ALL_ACCESS);
    assert_ne!(unsafe { EqualSid(ace_sid, security.owner_sid()) }, 0);
    security
        .verify_owner_and_dacl(&current)
        .expect("validate exact owner-only FA DACL");
}

#[test]
fn connect() {
    let (_temp, paths) = fixture("connect");
    let listener = NamedPipeListener::create(&paths).expect("create connection test pipe");
    std::thread::scope(|scope| {
        let server = scope.spawn(|| listener.accept());
        let client = NamedPipeStream::connect(&paths).expect("connect owner client");
        let server = server
            .join()
            .expect("join accepting thread")
            .expect("accept owner connection");
        drop(client);
        drop(server);
    });
}

#[test]
fn other() {
    let (_temp, paths) = fixture("other");
    let listener = NamedPipeListener::create(&paths).expect("create non-owner test pipe");
    let owner = current_user_sid().expect("query current token user SID");
    let security = listener
        .inspect_security()
        .expect("query real non-owner DACL");
    for kind in [WinAnonymousSid, WinWorldSid] {
        let other = well_known_sid(kind).expect("create well-known non-owner SID");
        let rights = effective_rights(&security, &other).expect("evaluate non-owner rights");
        assert_eq!(rights, 0);
        assert_transport_code(authorize_sid(&other, &owner), "MW-IPC-005");
    }
}

#[test]
fn roundtrip() {
    let (_temp, paths) = fixture("roundtrip");
    let listener = NamedPipeListener::create(&paths).expect("create roundtrip test pipe");
    std::thread::scope(|scope| {
        let server = scope.spawn(|| {
            let mut stream = listener.accept().expect("accept roundtrip client");
            let mut request = [0_u8; 4];
            stream
                .read_exact(&mut request)
                .expect("read roundtrip request");
            assert_eq!(&request, b"ping");
            stream.write_all(b"pong").expect("write roundtrip response");
            stream.flush().expect("flush roundtrip response");
        });
        let mut client = NamedPipeStream::connect(&paths).expect("connect roundtrip client");
        client.write_all(b"ping").expect("write roundtrip request");
        let mut response = [0_u8; 4];
        client
            .read_exact(&mut response)
            .expect("read roundtrip response");
        assert_eq!(&response, b"pong");
        server.join().expect("join roundtrip server");
    });
}

#[test]
fn local() {
    let (_temp, paths) = fixture("local");
    let listener = NamedPipeListener::create(&paths).expect("create local-only pipe");
    assert!(listener.reject_remote_clients());
    let flags = listener.native_flags().expect("query live pipe type flags");
    assert_ne!(flags & PIPE_SERVER_END, 0);
    assert_eq!(flags & PIPE_TYPE_MESSAGE, 0);

    let pipe_text = paths.socket_path.to_str().expect("Unicode local pipe path");
    let leaf = pipe_text
        .strip_prefix(LOCAL_PIPE_PREFIX)
        .expect("local pipe prefix");
    for host in ["localhost", "127.0.0.1", "remote-host"] {
        let remote = format!(r"\\{host}\pipe\{leaf}");
        let mut remote_paths = paths.clone();
        remote_paths.socket_path = PathBuf::from(&remote);
        assert_transport_code(NamedPipeStream::connect(&remote_paths), "MW-CFG-002");
    }
    for host in ["localhost", "127.0.0.1"] {
        let remote = format!(r"\\{host}\pipe\{leaf}");
        assert!(raw_open(&remote).is_err(), "remote pipe opened for {host}");
    }

    std::thread::scope(|scope| {
        let server = scope.spawn(|| listener.accept());
        let client = NamedPipeStream::connect(&paths).expect("connect after remote denials");
        let server = server
            .join()
            .expect("join local-only accepting thread")
            .expect("accept local owner after remote denials");
        drop(client);
        drop(server);
    });
}
