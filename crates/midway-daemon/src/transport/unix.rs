//! Unix-domain socket transport with native same-user authentication.

use std::fs;
use std::io::{self, Read, Write};
use std::mem::size_of;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, PermissionsExt};
use std::os::unix::io::RawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};

use midway_core::MidwayPaths;

use super::TransportError;

const SOCKET_MODE: u32 = 0o600;
const PARENT_MODE: u32 = 0o700;

/// Native credentials associated with a local IPC peer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerIdentity {
    /// Native effective user ID.
    pub uid: libc::uid_t,
    /// Native effective group ID.
    pub gid: libc::gid_t,
    /// Native process ID when supplied by the platform credential API.
    pub pid: Option<libc::pid_t>,
}

/// A bound Unix-domain socket listener.
#[derive(Debug)]
pub struct UdsListener {
    inner: UnixListener,
    path: PathBuf,
}

/// A connected Unix-domain stream whose peer has been authenticated.
#[derive(Debug)]
pub struct UdsStream {
    inner: UnixStream,
    peer: PeerIdentity,
}

/// Returns the maximum byte capacity of the platform socket-path array.
pub fn socket_path_capacity() -> usize {
    // SAFETY: `sockaddr_un` is a plain C data structure for which all-zero is valid storage.
    let address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    address.sun_path.len()
}

/// Returns the effective native identity of the current process.
pub fn current_identity() -> PeerIdentity {
    // SAFETY: these process-identity queries take no arguments and always succeed.
    let uid = unsafe { libc::geteuid() };
    // SAFETY: this process-identity query takes no arguments and always succeeds.
    let gid = unsafe { libc::getegid() };
    #[cfg(target_os = "linux")]
    let pid = {
        // SAFETY: this process-ID query takes no arguments and always succeeds.
        Some(unsafe { libc::getpid() })
    };
    #[cfg(not(target_os = "linux"))]
    let pid = None;
    PeerIdentity { uid, gid, pid }
}

/// Authorizes a native identity against the expected effective UID and GID.
pub fn authorize_identity(
    peer: PeerIdentity,
    expected: PeerIdentity,
) -> Result<(), TransportError> {
    if peer.pid.is_some_and(|pid| pid <= 0) {
        return Err(TransportError::peer_denied(
            "invalid native peer process ID",
        ));
    }
    if peer.uid != expected.uid || peer.gid != expected.gid {
        return Err(TransportError::peer_denied(
            "peer effective UID or GID differs from the current process",
        ));
    }
    Ok(())
}

/// Authenticates a connected standard-library Unix stream.
pub fn authenticate_peer(stream: &UnixStream) -> Result<PeerIdentity, TransportError> {
    authenticate_peer_fd(std::os::unix::io::AsRawFd::as_raw_fd(stream))
}

/// Queries and authorizes native peer credentials for a raw socket descriptor.
pub fn authenticate_peer_fd(fd: RawFd) -> Result<PeerIdentity, TransportError> {
    let peer = native_peer_identity(fd)?;
    authorize_identity(peer, current_identity())?;
    Ok(peer)
}

/// Queries platform-native credentials without accepting unknown or malformed data.
#[cfg(target_os = "macos")]
pub fn native_peer_identity(fd: RawFd) -> Result<PeerIdentity, TransportError> {
    // SAFETY: `xucred` is a C output structure whose all-zero representation is valid.
    let mut credentials: libc::xucred = unsafe { std::mem::zeroed() };
    let mut length = size_of::<libc::xucred>() as libc::socklen_t;
    // SAFETY: pointers refer to live, correctly sized writable output values for this call.
    let result = unsafe {
        libc::getsockopt(
            fd,
            libc::SOL_LOCAL,
            libc::LOCAL_PEERCRED,
            (&raw mut credentials).cast::<libc::c_void>(),
            &raw mut length,
        )
    };
    if result != 0 {
        let source = io::Error::last_os_error();
        return Err(TransportError::peer_denied_io(
            "LOCAL_PEERCRED lookup failed",
            source,
        ));
    }
    if length as usize != size_of::<libc::xucred>()
        || credentials.cr_version != libc::XUCRED_VERSION
        || credentials.cr_ngroups < 1
        || credentials.cr_ngroups as usize > credentials.cr_groups.len()
    {
        return Err(TransportError::peer_denied(
            "malformed LOCAL_PEERCRED response",
        ));
    }
    Ok(PeerIdentity {
        uid: credentials.cr_uid,
        gid: credentials.cr_groups[0],
        pid: None,
    })
}

/// Queries platform-native credentials without accepting unknown or malformed data.
#[cfg(target_os = "linux")]
pub fn native_peer_identity(fd: RawFd) -> Result<PeerIdentity, TransportError> {
    // SAFETY: `ucred` is a C output structure whose all-zero representation is valid.
    let mut credentials: libc::ucred = unsafe { std::mem::zeroed() };
    let mut length = size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: pointers refer to live, correctly sized writable output values for this call.
    let result = unsafe {
        libc::getsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut credentials).cast::<libc::c_void>(),
            &raw mut length,
        )
    };
    if result != 0 {
        let source = io::Error::last_os_error();
        return Err(TransportError::peer_denied_io(
            "SO_PEERCRED lookup failed",
            source,
        ));
    }
    if length as usize != size_of::<libc::ucred>() || credentials.pid <= 0 {
        return Err(TransportError::peer_denied(
            "malformed SO_PEERCRED response",
        ));
    }
    Ok(PeerIdentity {
        uid: credentials.uid,
        gid: credentials.gid,
        pid: Some(credentials.pid),
    })
}

/// Rejects peer lookup on Unix targets without a specified native credential contract.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn native_peer_identity(_fd: RawFd) -> Result<PeerIdentity, TransportError> {
    Err(TransportError::peer_denied(
        "native peer credentials are unsupported on this Unix target",
    ))
}

impl UdsListener {
    /// Binds an isolated socket, then enforces and verifies exact `0600` permissions.
    pub fn bind(paths: &MidwayPaths) -> Result<Self, TransportError> {
        let path = resolved_socket_path(paths)?;
        let parent = match path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => {
                return Err(TransportError::unsafe_path(
                    "socket endpoint has no parent directory",
                ));
            }
        };
        prepare_parent(parent)?;

        let inner = match UnixListener::bind(&path) {
            Ok(listener) => listener,
            Err(source)
                if matches!(
                    source.kind(),
                    io::ErrorKind::AlreadyExists | io::ErrorKind::AddrInUse
                ) =>
            {
                return Err(TransportError::peer_denied(
                    "socket endpoint already exists",
                ));
            }
            Err(source) => return Err(TransportError::io(source)),
        };
        let mut cleanup = SocketCleanup {
            path: path.clone(),
            armed: true,
        };
        if let Err(error) = secure_socket(&path) {
            drop(inner);
            return Err(error);
        }
        cleanup.armed = false;
        Ok(Self { inner, path })
    }

    /// Accepts one connection and authenticates it before exposing the stream.
    pub fn accept(&self) -> Result<UdsStream, TransportError> {
        let (inner, _) = self.inner.accept().map_err(TransportError::io)?;
        let peer = authenticate_peer(&inner)?;
        Ok(UdsStream { inner, peer })
    }

    /// Returns the resolved isolated filesystem endpoint.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl UdsStream {
    /// Connects to an isolated daemon socket and authenticates the listening peer.
    pub fn connect(paths: &MidwayPaths) -> Result<Self, TransportError> {
        let path = resolved_socket_path(paths)?;
        let inner = UnixStream::connect(path).map_err(TransportError::unreachable)?;
        let peer = authenticate_peer(&inner)?;
        Ok(Self { inner, peer })
    }

    /// Returns the authenticated native peer identity.
    pub fn peer(&self) -> &PeerIdentity {
        &self.peer
    }

    /// Returns the underlying stream for framed protocol adapters.
    pub fn inner(&self) -> &UnixStream {
        &self.inner
    }

    /// Returns the underlying stream mutably for framed protocol adapters.
    pub fn inner_mut(&mut self) -> &mut UnixStream {
        &mut self.inner
    }
}

impl Read for UdsStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buffer)
    }
}

impl Write for UdsStream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.inner.write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

#[derive(Debug)]
struct SocketCleanup {
    path: PathBuf,
    armed: bool,
}

impl Drop for SocketCleanup {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn resolved_socket_path(paths: &MidwayPaths) -> Result<PathBuf, TransportError> {
    let path = paths
        .ensure_isolated_write_target(&paths.socket_path)
        .map_err(|_| {
            TransportError::unsafe_path("socket endpoint is outside its isolated home or invalid")
        })?;
    let bytes = path.as_os_str().as_bytes();
    if bytes.contains(&0) {
        return Err(TransportError::unsafe_path(
            "socket endpoint contains an embedded NUL byte",
        ));
    }
    if bytes.len() >= socket_path_capacity() {
        return Err(TransportError::unsafe_path(
            "socket endpoint exceeds native sun_path capacity",
        ));
    }
    Ok(path)
}

fn prepare_parent(parent: &Path) -> Result<(), TransportError> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true).mode(PARENT_MODE);
    builder.create(parent).map_err(TransportError::io)?;
    fs::set_permissions(parent, fs::Permissions::from_mode(PARENT_MODE))
        .map_err(TransportError::io)?;
    let metadata = fs::symlink_metadata(parent).map_err(TransportError::io)?;
    if !metadata.file_type().is_dir() || metadata.permissions().mode() & 0o777 != PARENT_MODE {
        return Err(TransportError::unsafe_path(
            "socket parent is not a private directory",
        ));
    }
    Ok(())
}

fn secure_socket(path: &Path) -> Result<(), TransportError> {
    fs::set_permissions(path, fs::Permissions::from_mode(SOCKET_MODE))
        .map_err(TransportError::io)?;
    let metadata = fs::symlink_metadata(path).map_err(TransportError::io)?;
    if !metadata.file_type().is_socket() || metadata.permissions().mode() & 0o777 != SOCKET_MODE {
        return Err(TransportError::unsafe_path(
            "socket node type or permissions are unsafe",
        ));
    }
    Ok(())
}
