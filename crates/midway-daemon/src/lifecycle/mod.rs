//! Ownership of one daemon's on-disk identity and local endpoint.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use midway_core::MidwayPaths;
use serde::{Deserialize, Serialize};

use crate::transport::TransportError;

type Result<T> = std::result::Result<T, TransportError>;
const PID_FILE: &str = "midway.pid";
const LOCK_FILE: &str = "midway.lock";
const MAX_RECORD: u64 = 16 * 1024;

fn denied(reason: &'static str) -> TransportError {
    TransportError::peer_denied(reason)
}

fn inspect(error: io::Error) -> TransportError {
    TransportError::peer_denied_io("cannot establish daemon resource identity", error)
}

/// Process creation identity in the native platform's units.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StartId {
    #[cfg(target_os = "macos")]
    seconds: u64,
    #[cfg(target_os = "macos")]
    microseconds: u64,
    #[cfg(target_os = "linux")]
    boot_id: String,
    #[cfg(target_os = "linux")]
    ticks: u64,
    #[cfg(windows)]
    filetime: u64,
}

/// On-disk JSON published before a server signals readiness.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct InstanceRecord {
    /// Process ID in the local OS namespace.
    pub pid: u32,
    /// OS creation identity for this PID.
    pub start_id: StartId,
    /// Effective UID in decimal or Windows token user SID.
    pub owner: String,
    /// Configured pipe name or resolved Unix socket path.
    pub endpoint: PathBuf,
    #[cfg(unix)]
    socket: FileId,
}

impl InstanceRecord {
    /// Location of the published PID record under this instance's isolated home.
    pub fn path(paths: &MidwayPaths) -> PathBuf {
        #[cfg(windows)]
        let dir = paths.home.join(".midway-instance");
        #[cfg(unix)]
        let dir = &paths.home;
        dir.join(PID_FILE)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
struct FileId {
    device: u64,
    #[cfg(unix)]
    inode: u64,
    #[cfg(windows)]
    inode: [u8; 16],
}

#[derive(Debug)]
struct Published {
    record: InstanceRecord,
    id: FileId,
    // Keep the object alive so its filesystem ID cannot be recycled under us.
    _file: File,
}

fn read_record(path: &Path) -> Result<Option<Published>> {
    let mut file = match platform::open_record(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(inspect(e)),
    };
    let id = platform::regular_id(&file)?;
    let mut bytes = Vec::new();
    (&mut file)
        .take(MAX_RECORD + 1)
        .read_to_end(&mut bytes)
        .map_err(inspect)?;
    if bytes.len() as u64 > MAX_RECORD {
        return Err(denied("oversized daemon PID record"));
    }
    let record = serde_json::from_slice(&bytes).map_err(|_| denied("invalid daemon PID record"))?;
    Ok(Some(Published {
        record,
        id,
        _file: file,
    }))
}

/// Holds the stable OS lock across stale inspection, serving and cleanup.
#[derive(Debug)]
pub(crate) struct InstanceGuard {
    home: PathBuf,
    home_id: FileId,
    endpoint: PathBuf,
    #[cfg(unix)]
    parent_id: FileId,
    pid: u32,
    start_id: StartId,
    owner: String,
    previous: Option<Published>,
    published: Option<Published>,
    #[cfg(unix)]
    bound: Option<FileId>,
    _lock: File,
    #[cfg(windows)]
    _private_dir: File,
}

impl InstanceGuard {
    pub(crate) fn acquire(paths: &MidwayPaths) -> Result<Self> {
        if !paths.home.is_absolute() || paths.home.components().any(|c| c == Component::ParentDir) {
            return Err(denied("invalid daemon home"));
        }
        #[cfg(unix)]
        let home = {
            platform::check_home_parent(&paths.home)?;
            platform::ensure_directory(&paths.home)?;
            fs::canonicalize(&paths.home).map_err(inspect)?
        };
        #[cfg(windows)]
        let (home, private_dir) = platform::private_directory(&paths.home)?;
        let home_id = platform::directory_id(&home)?;
        let lock = platform::open_lock(&home.join(LOCK_FILE)).map_err(inspect)?;
        platform::regular_id(&lock)?;
        platform::lock(&lock)?;
        #[cfg(unix)]
        let (endpoint, parent_id) = unix_endpoint(paths, &home)?;
        #[cfg(windows)]
        let endpoint = paths.socket_path.clone();
        let pid = std::process::id();
        let (owner, start_id) =
            platform::process(pid)?.ok_or_else(|| denied("own process missing"))?;
        #[cfg(unix)]
        if owner != crate::transport::unix::current_identity().uid.to_string() {
            return Err(denied("own process UID cannot be verified"));
        }
        let previous = read_record(&home.join(PID_FILE))?;
        let guard = Self {
            home,
            home_id,
            endpoint,
            #[cfg(unix)]
            parent_id,
            pid,
            start_id,
            owner,
            previous,
            published: None,
            #[cfg(unix)]
            bound: None,
            _lock: lock,
            #[cfg(windows)]
            _private_dir: private_dir,
        };
        guard.check_previous()?;
        Ok(guard)
    }

    fn check_previous(&self) -> Result<()> {
        if let Some(previous) = &self.previous {
            let record = &previous.record;
            if record.owner != self.owner
                || record.endpoint != self.endpoint
                || record.pid == 0
                || !platform::valid_start(&record.start_id)
            {
                return Err(denied("untrusted daemon PID record"));
            }
            if let Some((owner, start_id)) = platform::process(record.pid)? {
                if owner != record.owner || start_id != record.start_id {
                    return Err(denied("recorded PID now identifies another process"));
                }
                return Err(denied("recorded daemon is still alive"));
            }
        }
        self.check_directories()?;
        #[cfg(unix)]
        if let Some(actual) = platform::socket_id(&self.endpoint)? {
            if self.previous.as_ref().map(|p| p.record.socket) != Some(actual) {
                return Err(denied("unidentified local socket"));
            }
            platform::confirm_refused(&self.endpoint)?;
            self.remove_socket(actual)?;
        }
        Ok(())
    }

    fn check_directories(&self) -> Result<()> {
        #[cfg(unix)]
        platform::check_home_parent(&self.home)?;
        if platform::directory_id(&self.home)? != self.home_id {
            return Err(denied("daemon home was replaced"));
        }
        #[cfg(unix)]
        if platform::directory_id(parent(&self.endpoint)?)? != self.parent_id
            || fs::canonicalize(parent(&self.endpoint)?).map_err(inspect)?
                != parent(&self.endpoint)?
        {
            return Err(denied("daemon socket directory was replaced"));
        }
        Ok(())
    }

    #[cfg(unix)]
    pub(crate) fn endpoint(&self) -> &Path {
        &self.endpoint
    }

    #[cfg(unix)]
    pub(crate) fn secure_bound_socket(&mut self) -> Result<()> {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let id = platform::socket_id(&self.endpoint)?
            .ok_or_else(|| denied("bound socket disappeared"))?;
        self.bound = Some(id);
        fs::set_permissions(&self.endpoint, fs::Permissions::from_mode(0o600)).map_err(inspect)?;
        if platform::socket_id(&self.endpoint)? != Some(id)
            || fs::symlink_metadata(&self.endpoint)
                .map_err(inspect)?
                .mode()
                & 0o777
                != 0o600
        {
            return Err(denied("bound socket identity or mode changed"));
        }
        Ok(())
    }

    #[cfg(unix)]
    fn remove_socket(&self, id: FileId) -> Result<()> {
        if platform::socket_id(&self.endpoint)? != Some(id) {
            return Err(denied("socket identity changed"));
        }
        fs::remove_file(&self.endpoint).map_err(inspect)
    }

    pub(crate) fn publish(&mut self) -> Result<()> {
        self.check_directories()?;
        let record = InstanceRecord {
            pid: self.pid,
            start_id: self.start_id.clone(),
            owner: self.owner.clone(),
            endpoint: self.endpoint.clone(),
            #[cfg(unix)]
            socket: self.bound.ok_or_else(|| denied("missing bound socket"))?,
        };
        let path = self.home.join(PID_FILE);
        // A crash may leave an unpublished temp file. Never reuse or delete that name.
        let mut suffix = 0u64;
        let (temp, mut file) = loop {
            let path = self
                .home
                .join(format!(".midway.pid.{}.{suffix}.tmp", self.pid));
            match platform::new_record(&path) {
                Ok(file) => break (path, file),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                    suffix = suffix
                        .checked_add(1)
                        .ok_or_else(|| denied("temporary filenames exhausted"))?;
                }
                Err(e) => return Err(inspect(e)),
            }
        };
        let id = platform::regular_id(&file)?;
        let result = (|| {
            serde_json::to_writer(&mut file, &record).map_err(|e| inspect(io::Error::other(e)))?;
            file.flush().map_err(inspect)?;
            let current = read_record(&path)?;
            if current.as_ref().map(|p| (&p.record, p.id))
                != self.previous.as_ref().map(|p| (&p.record, p.id))
            {
                return Err(denied("daemon PID record changed before publication"));
            }
            drop(current);
            self.previous = None;
            fs::rename(&temp, &path).map_err(inspect)
        })();
        if result.is_err() {
            if let Ok(check) = platform::open_record(&temp)
                && platform::regular_id(&check).ok() == Some(id)
            {
                let _ = fs::remove_file(&temp);
            }
            return result;
        }
        self.published = Some(Published {
            record,
            id,
            _file: file,
        });
        Ok(())
    }

    pub(crate) fn cleanup(&mut self) -> Result<()> {
        let published = self.published.take();
        #[cfg(unix)]
        let bound = self.bound.take();
        if published.is_none() {
            #[cfg(windows)]
            return Ok(());
            #[cfg(unix)]
            if bound.is_none() {
                return Ok(());
            }
        }
        self.check_directories()?;
        if platform::process(self.pid)? != Some((self.owner.clone(), self.start_id.clone())) {
            return Err(denied("shutdown process identity changed"));
        }
        let path = self.home.join(PID_FILE);
        if let Some(ours) = &published {
            let current = read_record(&path)?.ok_or_else(|| denied("missing daemon PID record"))?;
            if current.record != ours.record || current.id != ours.id {
                return Err(denied("refusing to unlink another daemon identity"));
            }
        }
        #[cfg(unix)]
        if let Some(socket) = bound {
            self.remove_socket(socket)?;
        }
        if published.is_some() {
            fs::remove_file(path).map_err(inspect)?;
        }
        Ok(())
    }
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}

#[cfg(unix)]
fn parent(path: &Path) -> Result<&Path> {
    path.parent()
        .ok_or_else(|| denied("missing socket directory"))
}

#[cfg(unix)]
fn unix_endpoint(paths: &MidwayPaths, home: &Path) -> Result<(PathBuf, FileId)> {
    use std::os::unix::ffi::OsStrExt;
    let relative = paths
        .socket_path
        .strip_prefix(&paths.home)
        .or_else(|_| paths.socket_path.strip_prefix(home))
        .map_err(|_| denied("socket outside daemon home"))?;
    if relative
        .components()
        .any(|c| !matches!(c, Component::Normal(_)))
        || relative.file_name().is_none()
    {
        return Err(denied("invalid socket path"));
    }
    let endpoint = home.join(relative);
    let bytes = endpoint.as_os_str().as_bytes();
    if endpoint.to_str().is_none()
        || bytes.contains(&0)
        || bytes.len() >= crate::transport::unix::socket_path_capacity()
    {
        return Err(TransportError::unsafe_path("invalid Unix socket address"));
    }
    if endpoint == home.join(PID_FILE) || endpoint == home.join(LOCK_FILE) {
        return Err(denied("socket aliases lifecycle metadata"));
    }
    let mut dir = home.to_owned();
    for component in parent(relative)?.components() {
        dir.push(component);
        platform::ensure_directory(&dir)?;
    }
    Ok((endpoint, platform::directory_id(&dir)?))
}

#[cfg(unix)]
mod platform {
    use super::*;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{
        DirBuilderExt, FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt,
    };

    fn uid() -> u32 {
        crate::transport::unix::current_identity().uid
    }

    pub(super) fn options() -> OpenOptions {
        let mut opts = OpenOptions::new();
        opts.mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY);
        opts
    }

    pub(super) fn open_record(path: &Path) -> io::Result<File> {
        options().read(true).open(path)
    }
    pub(super) fn open_lock(path: &Path) -> io::Result<File> {
        options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
    }
    pub(super) fn new_record(path: &Path) -> io::Result<File> {
        options().create_new(true).write(true).open(path)
    }

    fn owned_id(m: &fs::Metadata) -> Result<FileId> {
        if m.uid() != uid() {
            return Err(denied("foreign filesystem owner"));
        }
        Ok(FileId {
            device: m.dev(),
            inode: m.ino(),
        })
    }

    pub(super) fn regular_id(file: &File) -> Result<FileId> {
        let m = file.metadata().map_err(inspect)?;
        if !m.is_file() || m.nlink() != 1 || m.mode() & 0o022 != 0 {
            return Err(denied("untrusted regular file"));
        }
        owned_id(&m)
    }

    fn directory(path: &Path) -> Result<File> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
            .open(path)
            .map_err(inspect)?;
        let m = file.metadata().map_err(inspect)?;
        owned_id(&m)?;
        if m.mode() & 0o022 != 0 {
            return Err(denied("shared writable daemon directory"));
        }
        Ok(file)
    }

    // Bind and unlink are pathname operations. A private home alone is insufficient
    // if a different account can rename one of its ancestors during the check.
    pub(super) fn check_home_parent(home: &Path) -> Result<()> {
        let base = parent(home)?;
        let resolved = fs::canonicalize(base).map_err(inspect)?;
        for dir in base.ancestors().chain(resolved.ancestors()) {
            let m = fs::symlink_metadata(dir).map_err(inspect)?;
            // macOS exposes /tmp and /var through protected root-owned links.
            if m.is_symlink() && m.uid() == 0 {
                continue;
            }
            if !m.is_dir()
                || (m.uid() != uid() && m.uid() != 0)
                || (m.mode() & 0o022 != 0 && m.mode() & 0o1000 == 0)
            {
                return Err(denied("another account can replace the daemon directory"));
            }
        }
        Ok(())
    }

    pub(super) fn ensure_directory(path: &Path) -> Result<()> {
        match fs::DirBuilder::new().mode(0o700).create(path) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
            Err(e) => return Err(inspect(e)),
        }
        let file = directory(path)?;
        if file.metadata().map_err(inspect)?.mode() & 0o777 != 0o700 {
            file.set_permissions(fs::Permissions::from_mode(0o700))
                .map_err(inspect)?;
        }
        Ok(())
    }

    pub(super) fn directory_id(path: &Path) -> Result<FileId> {
        owned_id(&directory(path)?.metadata().map_err(inspect)?)
    }

    pub(super) fn socket_id(path: &Path) -> Result<Option<FileId>> {
        let m = match fs::symlink_metadata(path) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(inspect(e)),
        };
        if !m.file_type().is_socket() || m.nlink() != 1 {
            return Err(denied("unexpected socket node type or link count"));
        }
        owned_id(&m).map(Some)
    }

    pub(super) fn lock(file: &File) -> Result<()> {
        // SAFETY: file owns the descriptor for the lifetime of the lock.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err(inspect(io::Error::last_os_error()));
        }
        Ok(())
    }

    pub(super) fn confirm_refused(path: &Path) -> Result<()> {
        // A full live listen queue must never block takeover or count as a dead endpoint.
        // SAFETY: socket returns an owned fd on success.
        let raw = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0) };
        if raw < 0 {
            return Err(inspect(io::Error::last_os_error()));
        }
        // SAFETY: raw is freshly allocated above.
        let fd = unsafe { OwnedFd::from_raw_fd(raw) };
        // SAFETY: both commands take integer flags on a live fd.
        if unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) } < 0
            || unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) } < 0
        {
            return Err(inspect(io::Error::last_os_error()));
        }
        // SAFETY: sockaddr_un consists of integer fields and a fixed char array.
        let mut addr: libc::sockaddr_un = unsafe { std::mem::zeroed() };
        addr.sun_family = libc::AF_UNIX as _;
        let bytes = path.as_os_str().as_bytes();
        if bytes.len() >= addr.sun_path.len() {
            return Err(denied("socket path too long"));
        }
        for (dst, src) in addr.sun_path.iter_mut().zip(bytes) {
            *dst = *src as _;
        }
        let len = size_of::<libc::sockaddr_un>() as libc::socklen_t;
        #[cfg(target_os = "macos")]
        {
            addr.sun_len = len as u8;
        }
        // SAFETY: addr contains the checked NUL-terminated path and has the supplied size.
        if unsafe { libc::connect(fd.as_raw_fd(), (&raw const addr).cast(), len) } == 0 {
            return Err(denied("stale record names a listening socket"));
        }
        let err = io::Error::last_os_error();
        if err.kind() == io::ErrorKind::ConnectionRefused {
            Ok(())
        } else {
            Err(inspect(err))
        }
    }

    fn native_pid(pid: u32) -> Result<i32> {
        i32::try_from(pid)
            .ok()
            .filter(|p| *p > 0)
            .ok_or_else(|| denied("invalid native PID"))
    }

    fn confirm_absent(pid: i32) -> Result<Option<(String, StartId)>> {
        // SAFETY: signal zero checks existence/permissions without delivering a signal.
        if unsafe { libc::kill(pid, 0) } < 0 {
            let e = io::Error::last_os_error();
            if e.raw_os_error() == Some(libc::ESRCH) {
                return Ok(None);
            }
            return Err(inspect(e));
        }
        Err(denied("process exists but its identity is unavailable"))
    }

    #[cfg(target_os = "macos")]
    pub(super) fn process(pid: u32) -> Result<Option<(String, StartId)>> {
        let native = native_pid(pid)?;
        let size = size_of::<libc::proc_bsdinfo>() as i32;
        let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::uninit();
        // SAFETY: the selector and full output buffer are for the native proc_bsdinfo type.
        let len = unsafe {
            libc::proc_pidinfo(
                native,
                libc::PROC_PIDTBSDINFO,
                0,
                info.as_mut_ptr().cast(),
                size,
            )
        };
        if len <= 0 {
            return confirm_absent(native);
        }
        if len != size {
            return Err(denied("short native process identity"));
        }
        // SAFETY: proc_pidinfo initialized the complete structure.
        let info = unsafe { info.assume_init() };
        let start = StartId {
            seconds: info.pbi_start_tvsec,
            microseconds: info.pbi_start_tvusec,
        };
        if info.pbi_pid != pid || !valid_start(&start) {
            return Err(denied("invalid native process identity"));
        }
        Ok(Some((info.pbi_uid.to_string(), start)))
    }

    #[cfg(target_os = "macos")]
    pub(super) fn valid_start(start: &StartId) -> bool {
        start.seconds != 0 && start.microseconds < 1_000_000
    }

    #[cfg(target_os = "linux")]
    pub(super) fn valid_start(start: &StartId) -> bool {
        start.boot_id.len() == 36
            && start.boot_id.bytes().enumerate().all(|(i, b)| {
                if matches!(i, 8 | 13 | 18 | 23) {
                    b == b'-'
                } else {
                    b.is_ascii_hexdigit()
                }
            })
    }

    #[cfg(target_os = "linux")]
    pub(super) fn process(pid: u32) -> Result<Option<(String, StartId)>> {
        let native = native_pid(pid)?;
        let dir = match File::open(format!("/proc/{pid}")) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return confirm_absent(native),
            Err(e) => return Err(inspect(e)),
        };
        let owner = dir.metadata().map_err(inspect)?.uid();
        // SAFETY: the proc directory is pinned, and "stat" is a NUL-terminated constant.
        let raw = unsafe {
            libc::openat(
                dir.as_raw_fd(),
                c"stat".as_ptr(),
                libc::O_RDONLY | libc::O_CLOEXEC,
            )
        };
        if raw < 0 {
            let e = io::Error::last_os_error();
            return if e.kind() == io::ErrorKind::NotFound {
                confirm_absent(native)
            } else {
                Err(inspect(e))
            };
        }
        // SAFETY: openat returned a new owned file descriptor.
        let mut file = unsafe { File::from_raw_fd(raw) };
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(inspect)?;
        // comm need not be UTF-8; the fields after its last ')' are ASCII.
        let stat = String::from_utf8_lossy(&bytes);
        let end = stat
            .rfind(')')
            .ok_or_else(|| denied("invalid proc stat command"))?;
        let ticks = stat[end + 1..]
            .split_ascii_whitespace()
            .nth(19)
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| denied("missing proc stat starttime"))?;
        let boot_id = fs::read_to_string("/proc/sys/kernel/random/boot_id").map_err(inspect)?;
        let start = StartId {
            boot_id: boot_id.trim().to_owned(),
            ticks,
        };
        if !valid_start(&start) {
            return Err(denied("invalid Linux boot identity"));
        }
        Ok(Some((owner.to_string(), start)))
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use crate::server::windows_server::{
        owner_only_security_descriptor, sid_to_string, verify_owner_and_dacl,
    };
    use crate::transport::windows::current_user_sid;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::{
        ERROR_INSUFFICIENT_BUFFER, ERROR_INVALID_PARAMETER, FILETIME, INVALID_HANDLE_VALUE,
        STILL_ACTIVE,
    };
    use windows_sys::Win32::Security::Authorization::SE_FILE_OBJECT;
    use windows_sys::Win32::Security::{
        EqualSid, GetTokenInformation, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
    };
    use windows_sys::Win32::Storage::FileSystem::*;
    use windows_sys::Win32::System::IO::OVERLAPPED;
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, GetProcessTimes, OpenProcess, OpenProcessToken,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };

    fn secure_create<T>(
        path: &Path,
        create: impl FnOnce(*const u16, *const SECURITY_ATTRIBUTES) -> io::Result<T>,
    ) -> io::Result<T> {
        let sid = current_user_sid().map_err(io::Error::other)?;
        let descriptor = owner_only_security_descriptor(&sid).map_err(io::Error::other)?;
        let attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: 0,
        };
        let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
        if wide.contains(&0) {
            return Err(io::Error::other("invalid metadata path"));
        }
        wide.push(0);
        create(wide.as_ptr(), &attributes)
    }

    fn directory_handle(path: &Path) -> io::Result<File> {
        OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
    }

    pub(super) fn private_directory(root: &Path) -> Result<(PathBuf, File)> {
        // Create a protected child even when MIDWAY_HOME is an existing Windows profile directory.
        for ancestor in root.ancestors().filter(|p| !p.as_os_str().is_empty()) {
            use std::os::windows::fs::MetadataExt;
            match fs::symlink_metadata(ancestor) {
                Ok(m) if m.is_dir() && m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0 => {}
                Ok(_) => return Err(denied("reparse point in daemon home")),
                Err(e) if ancestor == root && e.kind() == io::ErrorKind::NotFound => (),
                Err(e) => return Err(inspect(e)),
            }
        }
        let dir = root.join(".midway-instance");
        for path in [root, dir.as_path()] {
            let created = secure_create(path, |name, attrs| {
                // SAFETY: both pointers and the security descriptor outlive this call.
                if unsafe { CreateDirectoryW(name, attrs) } == 0 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
            match created {
                Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(inspect(e)),
                _ => (),
            }
        }
        let handle = directory_handle(&dir).map_err(inspect)?;
        file_id(&handle, true)?;
        Ok((fs::canonicalize(dir).map_err(inspect)?, handle))
    }

    pub(super) fn directory_id(path: &Path) -> Result<FileId> {
        file_id(&directory_handle(path).map_err(inspect)?, true)
    }

    pub(super) fn open_record(path: &Path) -> io::Result<File> {
        OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
    }

    fn create_file(path: &Path, disposition: u32, share: u32) -> io::Result<File> {
        secure_create(path, |name, attrs| {
            // SAFETY: name and attributes remain valid and the resulting handle is owned.
            let raw = unsafe {
                CreateFileW(
                    name,
                    FILE_GENERIC_READ | FILE_GENERIC_WRITE,
                    share,
                    attrs,
                    disposition,
                    FILE_FLAG_OPEN_REPARSE_POINT,
                    null_mut(),
                )
            };
            if raw == INVALID_HANDLE_VALUE {
                return Err(io::Error::last_os_error());
            }
            // SAFETY: CreateFileW returned a fresh file handle.
            Ok(unsafe { File::from_raw_handle(raw) })
        })
    }

    pub(super) fn open_lock(path: &Path) -> io::Result<File> {
        create_file(path, OPEN_ALWAYS, FILE_SHARE_READ | FILE_SHARE_WRITE)
    }
    pub(super) fn new_record(path: &Path) -> io::Result<File> {
        create_file(
            path,
            CREATE_NEW,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
        )
    }

    fn file_id(file: &File, directory: bool) -> Result<FileId> {
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: the handle and complete typed output are valid.
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &raw mut info) } == 0 {
            return Err(inspect(io::Error::last_os_error()));
        }
        if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
            || (info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0) != directory
            || (!directory && info.nNumberOfLinks != 1)
        {
            return Err(denied("untrusted Windows metadata object"));
        }
        verify_owner_and_dacl(file, &current_user_sid()?, SE_FILE_OBJECT)
            .map_err(|e| inspect(io::Error::other(e)))?;
        let mut identity = FILE_ID_INFO::default();
        // SAFETY: FileIdInfo initializes the supplied full-width volume and file identity.
        if unsafe {
            GetFileInformationByHandleEx(
                file.as_raw_handle(),
                FileIdInfo,
                (&raw mut identity).cast(),
                size_of::<FILE_ID_INFO>() as u32,
            )
        } == 0
        {
            return Err(inspect(io::Error::last_os_error()));
        }
        Ok(FileId {
            device: identity.VolumeSerialNumber,
            inode: identity.FileId.Identifier,
        })
    }

    pub(super) fn regular_id(file: &File) -> Result<FileId> {
        file_id(file, false)
    }

    pub(super) fn lock(file: &File) -> Result<()> {
        let mut overlap = OVERLAPPED::default();
        // SAFETY: synchronous, nonblocking lock of byte zero; file stays open until cleanup.
        if unsafe {
            LockFileEx(
                file.as_raw_handle(),
                LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
                0,
                1,
                0,
                &raw mut overlap,
            )
        } == 0
        {
            return Err(inspect(io::Error::last_os_error()));
        }
        Ok(())
    }

    pub(super) fn valid_start(start: &StartId) -> bool {
        start.filetime != 0
    }

    pub(super) fn process(pid: u32) -> Result<Option<(String, StartId)>> {
        if pid == 0 {
            return Err(denied("invalid Windows PID"));
        }
        // SAFETY: requests a non-inheritable process handle with limited query rights.
        let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if raw.is_null() {
            let e = io::Error::last_os_error();
            return if e.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) {
                Ok(None)
            } else {
                Err(inspect(e))
            };
        }
        // SAFETY: OpenProcess returned an owned handle.
        let process = unsafe { OwnedHandle::from_raw_handle(raw) };
        let mut exit = 0;
        // SAFETY: the owned handle and output live through both process queries.
        if unsafe { GetExitCodeProcess(process.as_raw_handle(), &raw mut exit) } == 0 {
            return Err(inspect(io::Error::last_os_error()));
        }
        if exit != STILL_ACTIVE as u32 {
            return Ok(None);
        }
        let mut created = FILETIME::default();
        let mut ended = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        // SAFETY: distinct, correctly sized outputs and a live process handle.
        if unsafe {
            GetProcessTimes(
                raw,
                &raw mut created,
                &raw mut ended,
                &raw mut kernel,
                &raw mut user,
            )
        } == 0
        {
            return Err(inspect(io::Error::last_os_error()));
        }
        let start = StartId {
            filetime: (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime),
        };
        let mut token = null_mut();
        // SAFETY: token is a writable handle output associated with this process.
        if unsafe { OpenProcessToken(raw, TOKEN_QUERY, &raw mut token) } == 0 {
            return Err(inspect(io::Error::last_os_error()));
        }
        // SAFETY: OpenProcessToken succeeded.
        let token = unsafe { OwnedHandle::from_raw_handle(token) };
        let mut size = 0;
        // SAFETY: the first call obtains the required TOKEN_USER buffer length.
        unsafe {
            GetTokenInformation(
                token.as_raw_handle(),
                TokenUser,
                null_mut(),
                0,
                &raw mut size,
            )
        };
        if io::Error::last_os_error().raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER as i32)
            || (size as usize) < size_of::<TOKEN_USER>()
        {
            return Err(denied("invalid token user size"));
        }
        let mut buf = vec![0usize; (size as usize).div_ceil(size_of::<usize>())];
        // SAFETY: the buffer is aligned for TOKEN_USER and has at least size bytes.
        if unsafe {
            GetTokenInformation(
                token.as_raw_handle(),
                TokenUser,
                buf.as_mut_ptr().cast(),
                size,
                &raw mut size,
            )
        } == 0
        {
            return Err(inspect(io::Error::last_os_error()));
        }
        let current = current_user_sid()?;
        // SAFETY: TOKEN_USER and its SID are in the buffer initialized by GetTokenInformation.
        let sid = unsafe { (*buf.as_ptr().cast::<TOKEN_USER>()).User.Sid };
        if sid.is_null() || unsafe { EqualSid(sid, current.as_psid()) } == 0 {
            return Err(denied("foreign process token user"));
        }
        Ok(Some((
            sid_to_string(&current).map_err(|e| inspect(io::Error::other(e)))?,
            start,
        )))
    }
}
