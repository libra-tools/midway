//! Windows Named Pipe transport restricted to the current local user.

use std::ffi::{OsStr, c_void};
use std::fmt;
use std::io::{self, Read, Write};
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use midway_core::MidwayPaths;
use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_BROKEN_PIPE, ERROR_FILE_NOT_FOUND,
    ERROR_INSUFFICIENT_BUFFER, ERROR_NO_DATA, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED,
    ERROR_PIPE_NOT_CONNECTED, ERROR_SUCCESS, GENERIC_READ, GENERIC_WRITE, HANDLE,
    INVALID_HANDLE_VALUE, LocalFree,
};
use windows_sys::Win32::Security::Authorization::{
    BuildTrusteeWithSidW, ConvertSidToStringSidW,
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetEffectiveRightsFromAclW,
    GetSecurityInfo, SDDL_REVISION_1, SE_KERNEL_OBJECT, TRUSTEE_W,
};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACL, ACL_SIZE_INFORMATION, AclSizeInformation, CreateWellKnownSid,
    DACL_SECURITY_INFORMATION, EqualSid, GetAce, GetAclInformation, GetLengthSid,
    GetTokenInformation, IsValidSid, OWNER_SECURITY_INFORMATION, PSID, SECURITY_ATTRIBUTES,
    TOKEN_QUERY, TOKEN_USER, TokenUser, WELL_KNOWN_SID_TYPE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ALL_ACCESS, FILE_FLAG_FIRST_PIPE_INSTANCE, FlushFileBuffers, OPEN_EXISTING,
    PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeInfo, PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT, WaitNamedPipeW,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

use super::TransportError;

const LOCAL_PIPE_PREFIX: &str = r"\\.\pipe\";
const MAX_PIPE_LEAF_UTF16: usize = 240;
const PIPE_BUFFER_SIZE: u32 = 4096;
const PIPE_TIMEOUT_MS: u32 = 5000;
// Match the server reader: DisconnectNamedPipe yields ERROR_PIPE_NOT_CONNECTED on client ReadFile.
const EOF_PIPE_ERRORS: &[u32] = &[ERROR_BROKEN_PIPE, ERROR_NO_DATA, ERROR_PIPE_NOT_CONNECTED];
const MAX_SID_STRING_UNITS: usize = 4096;

/// Win32 access-allowed ACE discriminator.
pub const ACCESS_ALLOWED_ACE_TYPE: u8 = 0;

/// An aligned owned Windows SID.
#[derive(Clone)]
pub struct OwnedSid {
    storage: Vec<usize>,
    byte_len: u32,
}

impl fmt::Debug for OwnedSid {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OwnedSid")
            .field("byte_len", &self.byte_len)
            .finish_non_exhaustive()
    }
}

impl OwnedSid {
    /// Returns the SID pointer for Win32 calls while `self` remains alive.
    pub fn as_psid(&self) -> PSID {
        self.storage.as_ptr().cast_mut().cast::<c_void>()
    }

    /// Returns the native SID length in bytes.
    pub fn byte_len(&self) -> u32 {
        self.byte_len
    }
}

/// Owned security information queried from a live pipe handle.
pub struct PipeSecurity {
    _descriptor: LocalAllocation,
    owner: PSID,
    dacl: *mut ACL,
}

impl fmt::Debug for PipeSecurity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PipeSecurity")
            .field("owner", &self.owner)
            .field("dacl", &self.dacl)
            .finish_non_exhaustive()
    }
}

impl PipeSecurity {
    /// Returns the owner SID borrowed from the owned security descriptor.
    pub fn owner_sid(&self) -> PSID {
        self.owner
    }

    /// Returns the DACL borrowed from the owned security descriptor.
    pub fn dacl(&self) -> *const ACL {
        self.dacl
    }

    /// Verifies the current owner and the exact one-ACE owner-only DACL.
    pub fn verify_owner_and_dacl(&self, current: &OwnedSid) -> Result<(), TransportError> {
        validate_sid(self.owner)?;
        if !sids_equal(self.owner, current.as_psid()) {
            return Err(TransportError::peer_denied(
                "named pipe owner differs from the current token user",
            ));
        }
        if self.dacl.is_null() {
            return Err(TransportError::peer_denied("named pipe has a null DACL"));
        }

        let mut information = ACL_SIZE_INFORMATION::default();
        let info_result = unsafe {
            GetAclInformation(
                self.dacl,
                (&raw mut information).cast::<c_void>(),
                checked_u32(size_of::<ACL_SIZE_INFORMATION>())?,
                AclSizeInformation,
            )
        };
        if info_result == 0 {
            return Err(TransportError::peer_denied_io(
                "GetAclInformation failed",
                io::Error::last_os_error(),
            ));
        }
        if information.AceCount != 1 {
            return Err(TransportError::peer_denied(
                "named pipe DACL does not contain exactly one ACE",
            ));
        }

        let mut ace_pointer = null_mut::<c_void>();
        let ace_result = unsafe { GetAce(self.dacl, 0, &raw mut ace_pointer) };
        if ace_result == 0 {
            return Err(TransportError::peer_denied_io(
                "GetAce failed",
                io::Error::last_os_error(),
            ));
        }
        if ace_pointer.is_null() {
            return Err(TransportError::peer_denied("GetAce returned null"));
        }
        let ace = unsafe { &*ace_pointer.cast::<ACCESS_ALLOWED_ACE>() };
        let ace_sid = (&raw const ace.SidStart).cast_mut().cast::<c_void>();
        if ace.Header.AceType != ACCESS_ALLOWED_ACE_TYPE
            || ace.Header.AceFlags != 0
            || ace.Mask != FILE_ALL_ACCESS
            || !sids_equal(ace_sid, self.owner)
        {
            return Err(TransportError::peer_denied(
                "named pipe DACL is not the protected owner-only FA grant",
            ));
        }
        Ok(())
    }
}

/// A created Windows Named Pipe listener.
#[derive(Debug)]
pub struct NamedPipeListener {
    handle: OwnedHandle,
    name: String,
    reject_remote_clients: bool,
}

/// A connected synchronous Named Pipe byte stream.
#[derive(Debug)]
pub struct NamedPipeStream {
    handle: OwnedHandle,
}

#[derive(Debug)]
struct LocalAllocation(*mut c_void);

impl Drop for LocalAllocation {
    fn drop(&mut self) {
        if !self.0.is_null() {
            let _ = unsafe { LocalFree(self.0) };
        }
    }
}

impl NamedPipeListener {
    /// Creates a first-instance local pipe with an explicit protected owner-only DACL.
    pub fn create(paths: &MidwayPaths) -> Result<Self, TransportError> {
        let name = validated_pipe_name(&paths.socket_path)?;
        let current = current_user_sid()?;
        let descriptor = owner_only_security_descriptor(&current)?;
        let wide_name = wide_nul(&name);
        let mut attributes = SECURITY_ATTRIBUTES {
            nLength: checked_u32(size_of::<SECURITY_ATTRIBUTES>())?,
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: 0,
        };
        let raw = unsafe {
            CreateNamedPipeW(
                wide_name.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                PIPE_BUFFER_SIZE,
                PIPE_BUFFER_SIZE,
                PIPE_TIMEOUT_MS,
                &raw mut attributes,
            )
        };
        if raw == INVALID_HANDLE_VALUE || raw.is_null() {
            let source = io::Error::last_os_error();
            if error_is(
                &source,
                &[ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_PIPE_BUSY],
            ) {
                return Err(TransportError::peer_denied_io(
                    "named pipe already exists or access was denied",
                    source,
                ));
            }
            return Err(TransportError::io(source));
        }
        let handle = unsafe { OwnedHandle::from_raw_handle(raw as RawHandle) };
        let listener = Self {
            handle,
            name,
            reject_remote_clients: true,
        };
        listener.verify_current_user()?;
        Ok(listener)
    }

    /// Accepts one owner connection using synchronous Win32 pipe semantics.
    pub fn accept(&self) -> Result<NamedPipeStream, TransportError> {
        let result = unsafe { ConnectNamedPipe(self.raw_handle(), null_mut()) };
        if result == 0 {
            let source = io::Error::last_os_error();
            if !error_is(&source, &[ERROR_PIPE_CONNECTED]) {
                return Err(TransportError::io(source));
            }
        }
        let handle = self.handle.try_clone().map_err(TransportError::io)?;
        Ok(NamedPipeStream { handle })
    }

    /// Re-queries and validates the actual kernel owner and DACL.
    pub fn inspect_security(&self) -> Result<PipeSecurity, TransportError> {
        let mut owner = null_mut::<c_void>();
        let mut dacl = null_mut::<ACL>();
        let mut descriptor = null_mut::<c_void>();
        let result = unsafe {
            GetSecurityInfo(
                self.raw_handle(),
                SE_KERNEL_OBJECT,
                OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
                &raw mut owner,
                null_mut(),
                &raw mut dacl,
                null_mut(),
                &raw mut descriptor,
            )
        };
        if result != ERROR_SUCCESS {
            return Err(TransportError::peer_denied_io(
                "GetSecurityInfo failed",
                io::Error::from_raw_os_error(win32_code(result)),
            ));
        }
        if owner.is_null() || dacl.is_null() || descriptor.is_null() {
            if !descriptor.is_null() {
                let _ = unsafe { LocalFree(descriptor) };
            }
            return Err(TransportError::peer_denied(
                "GetSecurityInfo returned incomplete security data",
            ));
        }
        Ok(PipeSecurity {
            _descriptor: LocalAllocation(descriptor),
            owner,
            dacl,
        })
    }

    /// Re-queries the current token user and validates the real pipe handle.
    pub fn verify_current_user(&self) -> Result<(), TransportError> {
        let current = current_user_sid()?;
        self.inspect_security()?.verify_owner_and_dacl(&current)
    }

    /// Returns the validated local device-namespace pipe name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Reports whether this listener was created with remote-client rejection.
    pub fn reject_remote_clients(&self) -> bool {
        self.reject_remote_clients
    }

    /// Returns live pipe type/end flags from the actual server handle.
    pub fn native_flags(&self) -> Result<u32, TransportError> {
        let mut flags = 0_u32;
        let result = unsafe {
            GetNamedPipeInfo(
                self.raw_handle(),
                &raw mut flags,
                null_mut(),
                null_mut(),
                null_mut(),
            )
        };
        if result == 0 {
            return Err(TransportError::io(io::Error::last_os_error()));
        }
        Ok(flags)
    }

    fn raw_handle(&self) -> HANDLE {
        self.handle.as_raw_handle() as HANDLE
    }
}

impl AsRawHandle for NamedPipeListener {
    fn as_raw_handle(&self) -> RawHandle {
        self.handle.as_raw_handle()
    }
}

impl NamedPipeStream {
    /// Connects to a strictly validated local device-namespace pipe.
    pub fn connect(paths: &MidwayPaths) -> Result<Self, TransportError> {
        let name = validated_pipe_name(&paths.socket_path)?;
        let wide_name = wide_nul(&name);
        let deadline = Instant::now() + Duration::from_millis(u64::from(PIPE_TIMEOUT_MS));
        loop {
            let raw = unsafe {
                CreateFileW(
                    wide_name.as_ptr(),
                    GENERIC_READ | GENERIC_WRITE,
                    0,
                    null(),
                    OPEN_EXISTING,
                    0,
                    null_mut(),
                )
            };
            if raw != INVALID_HANDLE_VALUE && !raw.is_null() {
                let handle = unsafe { OwnedHandle::from_raw_handle(raw as RawHandle) };
                return Ok(Self { handle });
            }
            let source = io::Error::last_os_error();
            if error_is(&source, &[ERROR_ACCESS_DENIED]) {
                return Err(TransportError::peer_denied_io(
                    "named pipe owner-only access was denied",
                    source,
                ));
            }
            if error_is(&source, &[ERROR_FILE_NOT_FOUND]) {
                return Err(TransportError::unreachable(source));
            }
            if !error_is(&source, &[ERROR_PIPE_BUSY]) {
                return Err(TransportError::unreachable(source));
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(TransportError::unreachable(source));
            }
            let wait_ms = remaining.as_millis().clamp(1, u128::from(u32::MAX)) as u32;
            let wait_result = unsafe { WaitNamedPipeW(wide_name.as_ptr(), wait_ms) };
            if wait_result == 0 {
                return Err(TransportError::unreachable(io::Error::last_os_error()));
            }
        }
    }
}

impl Read for NamedPipeStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let requested = u32::try_from(buffer.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "read buffer exceeds u32"))?;
        let mut completed = 0_u32;
        let result = unsafe {
            ReadFile(
                self.handle.as_raw_handle() as HANDLE,
                buffer.as_mut_ptr(),
                requested,
                &raw mut completed,
                null_mut(),
            )
        };
        if result == 0 {
            let source = io::Error::last_os_error();
            if error_is(&source, EOF_PIPE_ERRORS) {
                return Ok(0);
            }
            return Err(source);
        }
        Ok(completed as usize)
    }
}

impl Write for NamedPipeStream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        let requested = u32::try_from(buffer.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "write buffer exceeds u32"))?;
        let mut completed = 0_u32;
        let result = unsafe {
            WriteFile(
                self.handle.as_raw_handle() as HANDLE,
                buffer.as_ptr(),
                requested,
                &raw mut completed,
                null_mut(),
            )
        };
        if result == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(completed as usize)
    }

    fn flush(&mut self) -> io::Result<()> {
        let result = unsafe { FlushFileBuffers(self.handle.as_raw_handle() as HANDLE) };
        if result == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

/// Returns the current process token's user SID in aligned owned storage.
pub fn current_user_sid() -> Result<OwnedSid, TransportError> {
    let mut raw_token = null_mut::<c_void>();
    let open_result =
        unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut raw_token) };
    if open_result == 0 || raw_token.is_null() || raw_token == INVALID_HANDLE_VALUE {
        return Err(TransportError::peer_denied_io(
            "OpenProcessToken failed",
            io::Error::last_os_error(),
        ));
    }
    let token = unsafe { OwnedHandle::from_raw_handle(raw_token as RawHandle) };
    let mut required = 0_u32;
    let first = unsafe {
        GetTokenInformation(
            token.as_raw_handle() as HANDLE,
            TokenUser,
            null_mut(),
            0,
            &raw mut required,
        )
    };
    if first != 0 {
        return Err(TransportError::peer_denied(
            "empty TokenUser query unexpectedly succeeded",
        ));
    }
    let first_error = io::Error::last_os_error();
    if !error_is(&first_error, &[ERROR_INSUFFICIENT_BUFFER]) || required == 0 {
        return Err(TransportError::peer_denied_io(
            "TokenUser size query failed",
            first_error,
        ));
    }
    let buffer_size = usize::try_from(required)
        .map_err(|_| TransportError::peer_denied("TokenUser size does not fit usize"))?;
    let mut buffer = aligned_buffer(buffer_size)?;
    let mut returned = 0_u32;
    let second = unsafe {
        GetTokenInformation(
            token.as_raw_handle() as HANDLE,
            TokenUser,
            buffer.as_mut_ptr().cast::<c_void>(),
            required,
            &raw mut returned,
        )
    };
    if second == 0 {
        return Err(TransportError::peer_denied_io(
            "TokenUser query failed",
            io::Error::last_os_error(),
        ));
    }
    let returned_size = usize::try_from(returned)
        .map_err(|_| TransportError::peer_denied("TokenUser result size does not fit usize"))?;
    if returned_size > buffer_size || returned_size < size_of::<TOKEN_USER>() {
        return Err(TransportError::peer_denied(
            "TokenUser returned an invalid size",
        ));
    }
    let user_sid = unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    copy_sid(user_sid)
}

/// Creates an aligned owned SID for a Win32 well-known SID type.
pub fn well_known_sid(kind: WELL_KNOWN_SID_TYPE) -> Result<OwnedSid, TransportError> {
    let mut required = 0_u32;
    let first = unsafe { CreateWellKnownSid(kind, null_mut(), null_mut(), &raw mut required) };
    if first != 0 {
        return Err(TransportError::peer_denied(
            "empty CreateWellKnownSid query unexpectedly succeeded",
        ));
    }
    let first_error = io::Error::last_os_error();
    if !error_is(&first_error, &[ERROR_INSUFFICIENT_BUFFER]) || required == 0 {
        return Err(TransportError::peer_denied_io(
            "CreateWellKnownSid size query failed",
            first_error,
        ));
    }
    let buffer_size = usize::try_from(required)
        .map_err(|_| TransportError::peer_denied("well-known SID size does not fit usize"))?;
    let mut buffer = aligned_buffer(buffer_size)?;
    let second = unsafe {
        CreateWellKnownSid(
            kind,
            null_mut(),
            buffer.as_mut_ptr().cast::<c_void>(),
            &raw mut required,
        )
    };
    if second == 0 {
        return Err(TransportError::peer_denied_io(
            "CreateWellKnownSid failed",
            io::Error::last_os_error(),
        ));
    }
    copy_sid(buffer.as_ptr().cast_mut().cast::<c_void>())
}

/// Authorizes only a SID identical to the current owner's SID.
pub fn authorize_sid(peer: &OwnedSid, owner: &OwnedSid) -> Result<(), TransportError> {
    validate_sid(peer.as_psid())?;
    validate_sid(owner.as_psid())?;
    if !sids_equal(peer.as_psid(), owner.as_psid()) {
        return Err(TransportError::peer_denied(
            "named pipe peer SID differs from the owner",
        ));
    }
    Ok(())
}

/// Computes effective rights for a SID against the real queried pipe DACL.
pub fn effective_rights(security: &PipeSecurity, sid: &OwnedSid) -> Result<u32, TransportError> {
    validate_sid(sid.as_psid())?;
    let mut trustee = TRUSTEE_W::default();
    unsafe { BuildTrusteeWithSidW(&raw mut trustee, sid.as_psid()) };
    let mut rights = 0_u32;
    let result =
        unsafe { GetEffectiveRightsFromAclW(security.dacl, &raw const trustee, &raw mut rights) };
    if result != ERROR_SUCCESS {
        return Err(TransportError::peer_denied_io(
            "GetEffectiveRightsFromAclW failed",
            io::Error::from_raw_os_error(win32_code(result)),
        ));
    }
    Ok(rights)
}

fn validated_pipe_name(path: &Path) -> Result<String, TransportError> {
    let text = path
        .to_str()
        .ok_or_else(|| TransportError::unsafe_path("named pipe path is not valid Unicode"))?;
    let leaf = text.strip_prefix(LOCAL_PIPE_PREFIX).ok_or_else(|| {
        TransportError::unsafe_path("named pipe path lacks the exact local device prefix")
    })?;
    if leaf.is_empty()
        || leaf.encode_utf16().count() > MAX_PIPE_LEAF_UTF16
        || leaf.contains(['\\', '/', '\0'])
        || leaf.contains("..")
        || leaf.trim() != leaf
    {
        return Err(TransportError::unsafe_path(
            "named pipe leaf is empty, remote, overlong, or malformed",
        ));
    }
    Ok(text.to_owned())
}

fn owner_only_security_descriptor(current: &OwnedSid) -> Result<LocalAllocation, TransportError> {
    let sid_string = sid_to_string(current)?;
    let sddl = format!("O:{sid_string}D:P(A;;FA;;;{sid_string})");
    let wide_sddl = wide_nul(&sddl);
    let mut descriptor = null_mut::<c_void>();
    let result = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            wide_sddl.as_ptr(),
            SDDL_REVISION_1,
            &raw mut descriptor,
            null_mut(),
        )
    };
    if result == 0 {
        return Err(TransportError::peer_denied_io(
            "owner-only SDDL conversion failed",
            io::Error::last_os_error(),
        ));
    }
    if descriptor.is_null() {
        return Err(TransportError::peer_denied(
            "owner-only SDDL conversion returned null",
        ));
    }
    Ok(LocalAllocation(descriptor))
}

fn sid_to_string(sid: &OwnedSid) -> Result<String, TransportError> {
    validate_sid(sid.as_psid())?;
    let mut raw_string = null_mut::<u16>();
    let result = unsafe { ConvertSidToStringSidW(sid.as_psid(), &raw mut raw_string) };
    if result == 0 {
        return Err(TransportError::peer_denied_io(
            "ConvertSidToStringSidW failed",
            io::Error::last_os_error(),
        ));
    }
    if raw_string.is_null() {
        return Err(TransportError::peer_denied(
            "ConvertSidToStringSidW returned null",
        ));
    }
    let allocation = LocalAllocation(raw_string.cast::<c_void>());
    let mut length = 0_usize;
    while length < MAX_SID_STRING_UNITS {
        if unsafe { *raw_string.add(length) } == 0 {
            let units = unsafe { std::slice::from_raw_parts(raw_string, length) };
            return String::from_utf16(units).map_err(|_| {
                TransportError::peer_denied("converted SID string is invalid UTF-16")
            });
        }
        length += 1;
    }
    drop(allocation);
    Err(TransportError::peer_denied(
        "converted SID string exceeds its bound",
    ))
}

fn copy_sid(source: PSID) -> Result<OwnedSid, TransportError> {
    validate_sid(source)?;
    let byte_len = unsafe { GetLengthSid(source) };
    let byte_size = usize::try_from(byte_len)
        .map_err(|_| TransportError::peer_denied("SID length does not fit usize"))?;
    if byte_size == 0 {
        return Err(TransportError::peer_denied("SID length is zero"));
    }
    let mut storage = aligned_buffer(byte_size)?;
    unsafe {
        std::ptr::copy_nonoverlapping(
            source.cast::<u8>(),
            storage.as_mut_ptr().cast::<u8>(),
            byte_size,
        );
    }
    let sid = OwnedSid { storage, byte_len };
    validate_sid(sid.as_psid())?;
    Ok(sid)
}

fn aligned_buffer(byte_size: usize) -> Result<Vec<usize>, TransportError> {
    let word_size = size_of::<usize>();
    let words = byte_size
        .checked_add(word_size - 1)
        .map(|size| size / word_size)
        .ok_or_else(|| TransportError::peer_denied("native security buffer size overflow"))?;
    if words == 0 {
        return Err(TransportError::peer_denied(
            "native security buffer is empty",
        ));
    }
    Ok(vec![0_usize; words])
}

fn validate_sid(sid: PSID) -> Result<(), TransportError> {
    if sid.is_null() || unsafe { IsValidSid(sid) } == 0 {
        return Err(TransportError::peer_denied("invalid native SID"));
    }
    Ok(())
}

fn sids_equal(left: PSID, right: PSID) -> bool {
    if left.is_null() || right.is_null() {
        return false;
    }
    unsafe { EqualSid(left, right) != 0 }
}

fn checked_u32(value: usize) -> Result<u32, TransportError> {
    u32::try_from(value)
        .map_err(|_| TransportError::peer_denied("native security structure size exceeds u32"))
}

fn wide_nul(text: &str) -> Vec<u16> {
    OsStr::new(text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn error_is(error: &io::Error, codes: &[u32]) -> bool {
    error
        .raw_os_error()
        .is_some_and(|actual| codes.iter().any(|code| win32_code(*code) == actual))
}

fn win32_code(code: u32) -> i32 {
    i32::try_from(code).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;
    use windows_sys::Win32::System::Pipes::DisconnectNamedPipe;

    use super::*;

    #[test]
    fn eof_pipe_errors_include_disconnect() {
        for code in [ERROR_BROKEN_PIPE, ERROR_NO_DATA, ERROR_PIPE_NOT_CONNECTED] {
            let err = io::Error::from_raw_os_error(win32_code(code));
            assert!(error_is(&err, EOF_PIPE_ERRORS), "expected EOF for {code}");
        }
        let denied = io::Error::from_raw_os_error(win32_code(ERROR_ACCESS_DENIED));
        assert!(!error_is(&denied, EOF_PIPE_ERRORS));
    }

    #[test]
    fn disconnect_named_pipe_reads_clean_eof() {
        let temp = TempDir::new().expect("create pipe EOF test directory");
        let unique = format!("fix04-eof-{}", std::process::id());
        let paths = MidwayPaths::isolated_for_test(temp.path(), &unique)
            .expect("construct isolated pipe paths");
        let listener = NamedPipeListener::create(&paths).expect("create test listener");
        std::thread::scope(|scope| {
            let accept = scope.spawn(|| listener.accept());
            let mut client = NamedPipeStream::connect(&paths).expect("connect client pipe");
            let server = accept
                .join()
                .expect("join accepting thread")
                .expect("accept client pipe");
            let disconnected =
                unsafe { DisconnectNamedPipe(server.handle.as_raw_handle() as HANDLE) };
            assert_ne!(
                disconnected,
                0,
                "DisconnectNamedPipe failed: {}",
                io::Error::last_os_error()
            );
            let mut buf = [0_u8; 16];
            let n = client.read(&mut buf).expect("disconnect maps to clean EOF");
            assert_eq!(n, 0);
            drop(server);
        });
    }
}
