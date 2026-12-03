//! A file's access list, kept when another file takes its place.
//!
//! A file made in a folder gets the folder's inheritable entries, and a
//! rename keeps the moved file's own, so a file written beside another and
//! renamed over it would otherwise bring the folder's access list with it.

use crate::backend::local_memory::LocalMemory;

use std::{ffi::OsStr, io, iter, os::windows::ffi::OsStrExt, path::Path, ptr};
use windows_sys::Win32::{
    Foundation::{ERROR_SUCCESS, FALSE, WIN32_ERROR},
    Security::{
        ACL,
        Authorization::{GetNamedSecurityInfoW, SE_FILE_OBJECT, SetNamedSecurityInfoW},
        DACL_SECURITY_INFORMATION, GetSecurityDescriptorControl,
        PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SE_DACL_PROTECTED,
        UNPROTECTED_DACL_SECURITY_INFORMATION,
    },
};

/// U+0000, which ends a wide string Windows reads.
const NUL: u16 = 0;

/// Gives the file at `to` the DACL of the file at `from`, so `to` can take
/// `from`'s place without changing who may read or change it.
///
/// A DACL that doesn't inherit from its folder stays that way. One that does
/// keeps inheriting, which gives the same entries, because both files are in
/// the same folder when one replaces the other. The owner is left alone,
/// since setting another account as owner needs a privilege the user
/// usually doesn't hold.
///
/// # Errors
///
/// Returns the error Windows gives when it can't read `from`'s DACL or set
/// `to`'s.
pub fn copy_file_access(from: &Path, to: &Path) -> io::Result<()> {
    let from = wide_nul(from.as_os_str());
    let mut dacl: *mut ACL = ptr::null_mut();
    let mut descriptor: PSECURITY_DESCRIPTOR = ptr::null_mut();
    // SAFETY: `from` is a NUL-terminated wide string that lives for the call,
    // and `dacl` and `descriptor` are valid places for what Windows writes.
    // Only the DACL is asked for, so the other out-pointers may be null.
    let read = unsafe {
        GetNamedSecurityInfoW(
            from.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            ptr::null_mut(),
            ptr::null_mut(),
            &raw mut dacl,
            ptr::null_mut(),
            &raw mut descriptor,
        )
    };
    if read != ERROR_SUCCESS {
        return Err(win32_error(read));
    }
    // SAFETY: `GetNamedSecurityInfoW` allocated `descriptor` with `LocalAlloc`
    // for the caller to free, and nothing else frees it. `dacl` points inside
    // it, so it stays valid until this is dropped at the end of the function.
    let descriptor = unsafe { LocalMemory::from_raw(descriptor) };

    let mut control = 0;
    let mut revision = 0;
    // SAFETY: `descriptor` is the valid descriptor Windows just wrote, and
    // `control` and `revision` are valid places for what it reads from it.
    let controlled = unsafe {
        GetSecurityDescriptorControl(descriptor.as_ptr(), &raw mut control, &raw mut revision)
    };
    if controlled == FALSE {
        return Err(io::Error::last_os_error());
    }
    let inheritance = if control & SE_DACL_PROTECTED == 0 {
        UNPROTECTED_DACL_SECURITY_INFORMATION
    } else {
        PROTECTED_DACL_SECURITY_INFORMATION
    };

    let to = wide_nul(to.as_os_str());
    // SAFETY: `to` is a NUL-terminated wide string that lives for the call,
    // and `dacl` is the DACL inside `descriptor`, which is still alive. A null
    // `dacl` is a null DACL, which Windows sets as it found it.
    let written = unsafe {
        SetNamedSecurityInfoW(
            to.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | inheritance,
            ptr::null_mut(),
            ptr::null_mut(),
            dacl,
            ptr::null(),
        )
    };
    if written != ERROR_SUCCESS {
        return Err(win32_error(written));
    }
    Ok(())
}

/// `text` as a NUL-terminated wide string.
fn wide_nul(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain(iter::once(NUL)).collect()
}

/// The Win32 error `code`, which these functions return rather than set as
/// the thread's last error.
fn win32_error(code: WIN32_ERROR) -> io::Error {
    i32::try_from(code).map_or_else(io::Error::other, io::Error::from_raw_os_error)
}
