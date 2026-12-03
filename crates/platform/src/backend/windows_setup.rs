//! What `setup` needs from Windows beyond the start type: the account it
//! works for, and the agent service's DACL, which says who may stop it.
//!
//! The DACL is read and written as SDDL text, the same form `sc.exe sdshow`
//! and `sc.exe sdset` use, so the edit is a pure text change that is unit
//! tested on its own.

use crate::{
    backend::{local_memory::LocalMemory, windows_backend::SERVICE_NAME},
    error::{Error as PlatformError, Result as PlatformResult},
    operation::Operation,
};

use std::{
    ffi::OsStr,
    io, iter, mem,
    ops::Range,
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    ptr, slice,
};
use windows_service::service::Service;
use windows_sys::{
    Win32::{
        Foundation::{ERROR_ACCESS_DENIED, ERROR_INSUFFICIENT_BUFFER, FALSE, GENERIC_ALL, HANDLE},
        Security::{
            Authorization::{
                ConvertSecurityDescriptorToStringSecurityDescriptorW, ConvertSidToStringSidW,
                ConvertStringSecurityDescriptorToSecurityDescriptorW, ConvertStringSidToSidW,
                SDDL_REVISION_1,
            },
            DACL_SECURITY_INFORMATION, GetTokenInformation, PSECURITY_DESCRIPTOR, PSID,
            TOKEN_QUERY, TOKEN_USER, TokenUser,
        },
        System::{
            Services::{
                QueryServiceObjectSecurity, SERVICE_QUERY_CONFIG, SERVICE_QUERY_STATUS,
                SERVICE_STOP, SetServiceObjectSecurity,
            },
            Threading::{GetCurrentProcess, OpenProcessToken},
        },
    },
    core::PWSTR,
};

/// U+0000, which ends a wide string Windows reads or writes.
const NUL: u16 = 0;

/// The letters that start each top-level part of an SDDL string, each
/// followed by [`PART_SEPARATOR`]: owner, group, DACL and SACL, from
/// Microsoft's "Security Descriptor String Format".
const PART_LETTERS: [char; 4] = ['O', 'G', 'D', 'S'];

/// The letter that starts the DACL part of an SDDL string.
const DACL_LETTER: char = 'D';

/// The letter that starts the SACL part of an SDDL string.
const SACL_LETTER: char = 'S';

/// What follows a part's letter in an SDDL string.
const PART_SEPARATOR: char = ':';

/// The DACL part's tag, which a descriptor with no DACL part gets with the
/// new ACE.
const DACL_TAG: &str = "D:";

/// What opens an ACE string. A conditional ACE nests more of them, so only
/// the outermost ones are ACEs of the DACL.
const ACE_OPEN: char = '(';

/// What closes an ACE string.
const ACE_CLOSE: char = ')';

/// What separates an ACE string's fields: type, flags, rights, object GUID,
/// inherited object GUID, SID, and for a conditional ACE its condition.
const ACE_FIELD_SEPARATOR: char = ';';

/// The most fields an ACE string is split into, so that a conditional ACE's
/// condition stays in one field and never shifts the SID.
const ACE_FIELD_LIMIT: usize = 7;

/// Which field of an ACE string holds its type.
const ACE_TYPE_FIELD: usize = 0;

/// Which field of an ACE string holds its rights.
const ACE_RIGHTS_FIELD: usize = 2;

/// Which field of an ACE string holds its SID.
const ACE_SID_FIELD: usize = 5;

/// The type of an ACE that allows access.
const ALLOW_ACE_TYPE: &str = "A";

/// The DACL flag of a descriptor whose DACL is null, which lets everyone do
/// everything.
const NO_ACCESS_CONTROL_FLAG: &str = "NO_ACCESS_CONTROL";

/// How rights written as a number start, as
/// `ConvertSecurityDescriptorToStringSecurityDescriptorW` writes them.
const HEX_PREFIX: &str = "0x";

/// The base of rights written as a number.
const HEX_RADIX: u32 = 16;

/// How long each right's code is, such as `WP`.
const RIGHT_CODE_LENGTH: usize = 2;

/// The right codes that stopping the service depends on, and the access bit
/// each stands for on a service: `CC` is query config, `LC` query status,
/// `WP` stop, and `GA` generic all, from Microsoft's "Service Security and
/// Access Rights" and the SDDL "ACE Strings" table. Every other code adds
/// nothing that stopping needs.
const RIGHT_CODES: [(&str, u32); 4] = [
    ("CC", SERVICE_QUERY_CONFIG),
    ("LC", SERVICE_QUERY_STATUS),
    ("WP", SERVICE_STOP),
    ("GA", GENERIC_ALL),
];

/// The rights `sshepherd stop` uses: it reads the status, which opens the
/// service with query-status and query-config rights, then opens it with
/// stop and query-status rights. All three are needed, unless
/// `GENERIC_ALL` gives everything.
const STOP_RIGHTS: u32 = SERVICE_STOP | SERVICE_QUERY_STATUS | SERVICE_QUERY_CONFIG;

/// The rights `setup` grants the user: `CC` to query the service's
/// configuration, `LC` to query its status, `RP` to start it and `WP` to stop
/// it. `CC`, `LC` and `RP` are there so that stopping works even outside the
/// Interactive group: `stop` first reads the status, which opens the service
/// with query-status and query-config rights, then opens it with stop and
/// query-status rights. They are in the order Windows writes them back, as
/// `sc.exe sdshow` shows them.
const STOP_ACE_RIGHTS: &str = "CCLCRPWP";

/// The account running sshepherd: its process token's user SID, as
/// `ConvertSidToStringSidW` writes it.
pub(crate) fn current_account() -> PlatformResult<String> {
    let mut token: HANDLE = ptr::null_mut();
    // SAFETY: `GetCurrentProcess` returns a pseudo-handle that never needs
    // closing, and `token` is a valid place for the opened token handle.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) } == FALSE {
        return Err(PlatformError::account_unknown(io::Error::last_os_error()));
    }
    // SAFETY: `OpenProcessToken` succeeded, so `token` is an open handle that
    // nothing else owns. `OwnedHandle` closes it when dropped.
    let token = unsafe { OwnedHandle::from_raw_handle(token) };

    let mut needed = 0;
    // SAFETY: a null buffer of length 0 only asks how long the answer is,
    // which Windows writes to `needed`.
    let sized = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            ptr::null_mut(),
            0,
            &raw mut needed,
        )
    };
    if sized == FALSE {
        let error = io::Error::last_os_error();
        if !is_code(&error, ERROR_INSUFFICIENT_BUFFER) {
            return Err(PlatformError::account_unknown(error));
        }
    }
    let mut buffer = aligned_buffer(needed).map_err(PlatformError::account_unknown)?;
    let length = byte_length(&buffer).map_err(PlatformError::account_unknown)?;
    // SAFETY: `token` is open with `TOKEN_QUERY` access, and `buffer` holds
    // `length` bytes, which Windows writes no more than.
    let read = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            buffer.as_mut_ptr().cast(),
            length,
            &raw mut needed,
        )
    };
    if read == FALSE {
        return Err(PlatformError::account_unknown(io::Error::last_os_error()));
    }
    // SAFETY: `GetTokenInformation` filled `buffer` with a `TOKEN_USER`, and
    // the buffer is aligned for it. The SID it points to is inside `buffer`,
    // which lives until this function returns.
    let user = unsafe { buffer.as_ptr().cast::<TOKEN_USER>().read() };
    // SAFETY: `user.User.Sid` is the valid SID Windows just wrote.
    unsafe { sid_string(user.User.Sid) }.map_err(PlatformError::account_unknown)
}

/// `account` as a SID that Windows parsed and wrote back, so that it is a
/// real SID in its usual form, and can never add anything else to an SDDL
/// string it is put in.
///
/// # Errors
///
/// Returns [`PlatformError::AccountInvalid`] when Windows does not read
/// `account` as a SID.
pub(crate) fn canonical_account(account: &str) -> PlatformResult<String> {
    if account.contains(char::from(0_u8)) {
        return Err(PlatformError::account_invalid(account.to_owned()));
    }
    let wide = wide_nul(account);
    let mut sid: PSID = ptr::null_mut();
    // SAFETY: `wide` is a NUL-terminated wide string that lives for the call,
    // and `sid` is a valid place for the SID Windows allocates.
    if unsafe { ConvertStringSidToSidW(wide.as_ptr(), &raw mut sid) } == FALSE {
        return Err(PlatformError::account_invalid(account.to_owned()));
    }
    // SAFETY: `ConvertStringSidToSidW` allocated `sid` with `LocalAlloc` for
    // the caller to free, and nothing else frees it.
    let sid = unsafe { LocalMemory::from_raw(sid) };
    // SAFETY: `sid` holds the valid SID Windows just parsed. Writing back a SID
    // Windows just parsed does not fail in practice, and if it did, the text
    // would still not be a SID sshepherd can use.
    unsafe { sid_string(sid.as_ptr()) }
        .map_err(|_| PlatformError::account_invalid(account.to_owned()))
}

/// `sid`, an ACE's SID as Windows writes it, in the `S-1-…` form, or `None`
/// when Windows does not read it as a SID. Windows writes some SIDs back as
/// SDDL aliases, such as `LA` for the built-in Administrator, and this turns
/// an alias into the SID it stands for, so it can be compared with an
/// account.
pub(crate) fn full_sid(sid: &str) -> Option<String> {
    canonical_account(sid).ok()
}

/// The DACL of `service`, as SDDL text. Only the DACL is asked for, so no
/// privilege to read the audit settings is needed.
///
/// # Errors
///
/// Returns [`PlatformError::AccessDenied`] when Windows refuses, and
/// [`PlatformError::SecurityRead`] for any other failure.
pub(crate) fn service_dacl(service: &Service) -> PlatformResult<String> {
    let mut needed = 0;
    // SAFETY: `service` keeps its handle open for the call, and a null buffer
    // of length 0 only asks how long the descriptor is.
    let sized = unsafe {
        QueryServiceObjectSecurity(
            service.raw_handle(),
            DACL_SECURITY_INFORMATION,
            ptr::null_mut(),
            0,
            &raw mut needed,
        )
    };
    if sized == FALSE {
        let error = io::Error::last_os_error();
        if !is_code(&error, ERROR_INSUFFICIENT_BUFFER) {
            return Err(security_read_error(error));
        }
    }
    let mut buffer = aligned_buffer(needed).map_err(security_read_error)?;
    let length = byte_length(&buffer).map_err(security_read_error)?;
    // SAFETY: `service` keeps its handle open for the call, and `buffer` holds
    // `length` bytes, which Windows writes no more than.
    let read = unsafe {
        QueryServiceObjectSecurity(
            service.raw_handle(),
            DACL_SECURITY_INFORMATION,
            buffer.as_mut_ptr().cast(),
            length,
            &raw mut needed,
        )
    };
    if read == FALSE {
        return Err(security_read_error(io::Error::last_os_error()));
    }
    let mut text: PWSTR = ptr::null_mut();
    // SAFETY: `buffer` holds the self-relative security descriptor Windows
    // just wrote, and `text` is a valid place for the string it allocates.
    let converted = unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            buffer.as_mut_ptr().cast(),
            SDDL_REVISION_1,
            DACL_SECURITY_INFORMATION,
            &raw mut text,
            ptr::null_mut(),
        )
    };
    if converted == FALSE {
        return Err(security_read_error(io::Error::last_os_error()));
    }
    // SAFETY: the conversion allocated `text` with `LocalAlloc` for the caller
    // to free, and nothing else frees it.
    let text = unsafe { LocalMemory::from_raw(text.cast()) };
    // SAFETY: `text` is the NUL-terminated wide string Windows just wrote, and
    // it lives until this function returns.
    unsafe { wide_string(text.as_ptr().cast()) }.map_err(security_read_error)
}

/// Replaces the DACL of `service` with the one in `sddl`, leaving its owner,
/// group and audit settings alone.
///
/// # Errors
///
/// Returns [`PlatformError::AccessDenied`] when Windows refuses, and
/// [`PlatformError::SecurityWrite`] for any other failure, including `sddl`
/// not being a security descriptor.
pub(crate) fn set_service_dacl(service: &Service, sddl: &str) -> PlatformResult<()> {
    let wide = wide_nul(sddl);
    let mut descriptor: PSECURITY_DESCRIPTOR = ptr::null_mut();
    // SAFETY: `wide` is a NUL-terminated wide string that lives for the call,
    // and `descriptor` is a valid place for the descriptor Windows allocates.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            wide.as_ptr(),
            SDDL_REVISION_1,
            &raw mut descriptor,
            ptr::null_mut(),
        )
    };
    if converted == FALSE {
        return Err(security_write_error(io::Error::last_os_error()));
    }
    // SAFETY: the conversion allocated `descriptor` with `LocalAlloc` for the
    // caller to free, and nothing else frees it.
    let descriptor = unsafe { LocalMemory::from_raw(descriptor) };
    // SAFETY: `service` keeps its handle open for the call, and `descriptor`
    // is the valid security descriptor Windows just built.
    let written = unsafe {
        SetServiceObjectSecurity(
            service.raw_handle(),
            DACL_SECURITY_INFORMATION,
            descriptor.as_ptr(),
        )
    };
    if written == FALSE {
        return Err(security_write_error(io::Error::last_os_error()));
    }
    Ok(())
}

/// Whether the DACL in `sddl` lets `account` stop the service the way
/// `sshepherd stop` does, which also reads its status first.
///
/// The rights of every allow ACE at the top level of the DACL that names
/// `account` are combined, as Windows combines them. They allow it when they
/// hold stop, query-status and query-config rights, or generic all. Each
/// ACE's rights are a numeric mask, or two-letter codes that are split apart
/// first, so two codes that happen to spell `WP` across their boundary don't
/// count.
///
/// An ACE names `account` when its SID is `account`, ignoring case, or when
/// `full_sid` turns it into `account`. Windows writes some SIDs back as
/// aliases, such as `LA` for the built-in Administrator and `SY` for System,
/// so `full_sid` gives the `S-1-…` form of an alias, or `None`.
///
/// A descriptor with no DACL, or a null one, lets everyone do everything, so
/// it allows stopping too.
pub(crate) fn dacl_allows_stop(
    sddl: &str,
    account: &str,
    full_sid: impl Fn(&str) -> Option<String>,
) -> bool {
    let Some(dacl) = dacl_range(sddl).and_then(|range| sddl.get(range)) else {
        return true;
    };
    let flags = dacl.split(ACE_OPEN).next().unwrap_or_default();
    if flags.contains(NO_ACCESS_CONTROL_FLAG) {
        return true;
    }
    let granted = top_level_aces(dacl)
        .into_iter()
        .filter_map(|ace| rights_allowed(ace, account, &full_sid))
        .fold(0, |granted, rights| granted | rights);
    granted & GENERIC_ALL != 0 || granted & STOP_RIGHTS == STOP_RIGHTS
}

/// `sddl` with an ACE added at the end of its DACL that lets `account` query,
/// start and stop the service: before a top-level SACL part if there is one,
/// and otherwise at the end. A descriptor with no DACL part gets one holding
/// only that ACE.
pub(crate) fn with_stop_ace(sddl: &str, account: &str) -> String {
    // An ACE string's fields are type, flags, rights, object GUID, inherited
    // object GUID and SID; this one leaves the flags and GUIDs empty.
    let ace = format!("{ACE_OPEN}{ALLOW_ACE_TYPE};;{STOP_ACE_RIGHTS};;;{account}{ACE_CLOSE}");
    let (position, insert) = match dacl_range(sddl) {
        Some(range) => (range.end, ace),
        None => {
            let sacl = top_level_parts(sddl)
                .into_iter()
                .find(|(_, letter)| *letter == SACL_LETTER)
                .map_or(sddl.len(), |(position, _)| position);
            (sacl, format!("{DACL_TAG}{ace}"))
        }
    };
    let (before, after) = sddl.split_at_checked(position).unwrap_or((sddl, ""));
    format!("{before}{insert}{after}")
}

/// Where each top-level part of `sddl` starts, and its letter. A letter
/// counts only outside every ACE, and only when [`PART_SEPARATOR`] follows
/// it.
fn top_level_parts(sddl: &str) -> Vec<(usize, char)> {
    let mut depth: usize = 0;
    let mut parts = Vec::new();
    let mut characters = sddl.char_indices().peekable();
    while let Some((position, character)) = characters.next() {
        match character {
            ACE_OPEN => depth = depth.saturating_add(1),
            ACE_CLOSE => depth = depth.saturating_sub(1),
            letter
                if depth == 0
                    && PART_LETTERS.contains(&letter)
                    && characters
                        .peek()
                        .is_some_and(|(_, next)| *next == PART_SEPARATOR) =>
            {
                parts.push((position, letter));
            }
            _ => {}
        }
    }
    parts
}

/// The bytes of `sddl` that hold its DACL: from just after `D:` to the start
/// of the next top-level part, or the end. `None` when there is no DACL part.
fn dacl_range(sddl: &str) -> Option<Range<usize>> {
    let parts = top_level_parts(sddl);
    let (position, _) = parts.iter().find(|(_, letter)| *letter == DACL_LETTER)?;
    let start = position.checked_add(DACL_TAG.len())?;
    let end = parts
        .iter()
        .map(|(next, _)| *next)
        .find(|next| next > position)
        .unwrap_or(sddl.len());
    Some(start..end)
}

/// The ACE strings at the top level of `dacl`, without their parentheses.
fn top_level_aces(dacl: &str) -> Vec<&str> {
    let mut depth: usize = 0;
    let mut start = None;
    let mut aces = Vec::new();
    for (position, character) in dacl.char_indices() {
        match character {
            ACE_OPEN => {
                if depth == 0 {
                    start = position.checked_add(ACE_OPEN.len_utf8());
                }
                depth = depth.saturating_add(1);
            }
            ACE_CLOSE => {
                depth = depth.saturating_sub(1);
                if depth == 0
                    && let Some(begin) = start.take()
                {
                    aces.extend(dacl.get(begin..position));
                }
            }
            _ => {}
        }
    }
    aces
}

/// The rights `ace`, an ACE string without its parentheses, allows
/// `account`, or `None` when it is not an allow ACE naming `account`, as
/// [`dacl_allows_stop`] says, or its rights can't be read.
fn rights_allowed(
    ace: &str,
    account: &str,
    full_sid: impl Fn(&str) -> Option<String>,
) -> Option<u32> {
    let fields: Vec<&str> = ace.splitn(ACE_FIELD_LIMIT, ACE_FIELD_SEPARATOR).collect();
    let kind = fields.get(ACE_TYPE_FIELD)?;
    let rights = fields.get(ACE_RIGHTS_FIELD)?;
    let sid = fields.get(ACE_SID_FIELD)?;
    let names_account = || {
        sid.eq_ignore_ascii_case(account)
            || full_sid(sid).is_some_and(|full| full.eq_ignore_ascii_case(account))
    };
    if *kind != ALLOW_ACE_TYPE || !names_account() {
        return None;
    }
    rights_mask(rights)
}

/// An ACE's `rights` as an access mask, holding only the bits
/// [`RIGHT_CODES`] names when they are written as codes, or `None` when they
/// are neither a number nor whole two-letter codes.
fn rights_mask(rights: &str) -> Option<u32> {
    if let Some(hex) = rights.strip_prefix(HEX_PREFIX) {
        return u32::from_str_radix(hex, HEX_RADIX).ok();
    }
    if !rights.len().is_multiple_of(RIGHT_CODE_LENGTH) {
        return None;
    }
    let mask = rights
        .as_bytes()
        .chunks(RIGHT_CODE_LENGTH)
        .filter_map(|code| {
            RIGHT_CODES
                .iter()
                .find(|(name, _)| name.as_bytes() == code)
                .map(|(_, right)| *right)
        })
        .fold(0, |mask, right| mask | right);
    Some(mask)
}

/// The error for a failure to read the service's DACL.
fn security_read_error(source: io::Error) -> PlatformError {
    if is_code(&source, ERROR_ACCESS_DENIED) {
        PlatformError::access_denied(Operation::Setup, SERVICE_NAME)
    } else {
        PlatformError::security_read(SERVICE_NAME, source)
    }
}

/// The error for a failure to change the service's DACL.
fn security_write_error(source: io::Error) -> PlatformError {
    if is_code(&source, ERROR_ACCESS_DENIED) {
        PlatformError::access_denied(Operation::Setup, SERVICE_NAME)
    } else {
        PlatformError::security_write(SERVICE_NAME, source)
    }
}

/// Whether `error` is the Win32 error `code`.
fn is_code(error: &io::Error, code: u32) -> bool {
    error.raw_os_error().and_then(|raw| u32::try_from(raw).ok()) == Some(code)
}

/// A zeroed buffer of at least `bytes` bytes, aligned for any Windows
/// structure that holds pointers.
fn aligned_buffer(bytes: u32) -> io::Result<Vec<usize>> {
    let bytes = usize::try_from(bytes).map_err(io::Error::other)?;
    Ok(vec![0; bytes.div_ceil(mem::size_of::<usize>())])
}

/// The length of `buffer` in bytes, as Windows takes it.
fn byte_length(buffer: &[usize]) -> io::Result<u32> {
    u32::try_from(mem::size_of_val(buffer)).map_err(io::Error::other)
}

/// `text` as a NUL-terminated wide string.
fn wide_nul(text: &str) -> Vec<u16> {
    OsStr::new(text)
        .encode_wide()
        .chain(iter::once(NUL))
        .collect()
}

/// The SID `sid` as text, such as `S-1-5-21-…-1001`.
///
/// # Safety
///
/// `sid` must point to a valid SID that lives for the call.
unsafe fn sid_string(sid: PSID) -> io::Result<String> {
    let mut text: PWSTR = ptr::null_mut();
    // SAFETY: the caller promised `sid` is valid, and `text` is a valid place
    // for the string Windows allocates.
    if unsafe { ConvertSidToStringSidW(sid, &raw mut text) } == FALSE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `ConvertSidToStringSidW` allocated `text` with `LocalAlloc` for
    // the caller to free, and nothing else frees it.
    let text = unsafe { LocalMemory::from_raw(text.cast()) };
    // SAFETY: `text` is the NUL-terminated wide string Windows just wrote, and
    // it lives until this function returns.
    unsafe { wide_string(text.as_ptr().cast()) }
}

/// The NUL-terminated wide string at `pointer`, as UTF-8.
///
/// # Safety
///
/// `pointer` must point to a NUL-terminated wide string that lives for the
/// call.
unsafe fn wide_string(pointer: *const u16) -> io::Result<String> {
    let mut length: usize = 0;
    // SAFETY: the caller promised the string ends with a NUL, so every unit up
    // to and including it can be read.
    while unsafe { *pointer.add(length) } != NUL {
        length = length.saturating_add(1);
    }
    // SAFETY: the `length` units before the NUL were just read, so they are
    // valid for as long as the string lives.
    let units = unsafe { slice::from_raw_parts(pointer, length) };
    String::from_utf16(units).map_err(io::Error::other)
}
