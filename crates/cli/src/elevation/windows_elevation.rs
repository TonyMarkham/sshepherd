use crate::{
    cli::ATTACH_CONSOLE_FLAG,
    elevation::command_line::{command_line, wide_nul},
    error::{Error as CliError, Result as CliResult},
};

use std::{
    env,
    ffi::{OsStr, OsString},
    fs::OpenOptions,
    io, mem,
    os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle, OwnedHandle},
    process::{self, ExitCode},
    ptr,
};
use windows_sys::Win32::{
    Foundation::{ERROR_CANCELLED, FALSE, HANDLE, WAIT_FAILED},
    Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation},
    System::{
        Console::{AttachConsole, FreeConsole, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle},
        Threading::{
            GetCurrentProcess, GetExitCodeProcess, INFINITE, OpenProcessToken, WaitForSingleObject,
        },
    },
    UI::{
        Shell::{SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
        WindowsAndMessaging::SW_HIDE,
    },
};

/// The `ShellExecuteExW` verb that starts a program with administrator
/// rights, showing a UAC prompt first.
const RUNAS_VERB: &str = "runas";

/// What a long flag starts with on the command line, before its name.
const LONG_FLAG_PREFIX: &str = "--";

/// The name that opens the active screen buffer of the console a process is
/// attached to, from the "Console Handles" page of Microsoft's console
/// documentation.
const CONSOLE_OUTPUT: &str = "CONOUT$";

/// The value of `TOKEN_ELEVATION::TokenIsElevated` for a token without
/// administrator rights. Microsoft's `TOKEN_ELEVATION` documentation defines
/// any other value as elevated.
const NOT_ELEVATED: u32 = 0;

/// Whether this process already has administrator rights.
pub(crate) fn is_elevated() -> CliResult<bool> {
    let mut token: HANDLE = ptr::null_mut();
    // SAFETY: `GetCurrentProcess` returns a pseudo-handle that never needs
    // closing, and `token` is a valid place for the opened token handle.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) } == FALSE {
        return Err(CliError::elevation_check(io::Error::last_os_error()));
    }
    // SAFETY: `OpenProcessToken` succeeded, so `token` is an open handle that
    // nothing else owns. `OwnedHandle` closes it when dropped.
    let token = unsafe { OwnedHandle::from_raw_handle(token) };

    let mut elevation = TOKEN_ELEVATION {
        TokenIsElevated: NOT_ELEVATED,
    };
    let size = u32::try_from(mem::size_of::<TOKEN_ELEVATION>())
        .map_err(|source| CliError::elevation_check(io::Error::other(source)))?;
    let mut written = 0;
    // SAFETY: `token` is open with `TOKEN_QUERY` access, and `elevation` is a
    // `TOKEN_ELEVATION` of `size` bytes, which is what `TokenElevation` fills.
    let read = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenElevation,
            (&raw mut elevation).cast(),
            size,
            &raw mut written,
        )
    };
    if read == FALSE {
        return Err(CliError::elevation_check(io::Error::last_os_error()));
    }
    Ok(elevation.TokenIsElevated != NOT_ELEVATED)
}

/// Starts this same command again with administrator rights, showing a UAC
/// prompt, waits for it, and returns its exit code.
///
/// The elevated copy gets the hidden `--attach-console` flag with this
/// process's ID, so it writes to this terminal.
pub(crate) fn relaunch_elevated() -> CliResult<ExitCode> {
    let exe = env::current_exe().map_err(CliError::current_exe)?;
    let directory = env::current_dir().map_err(CliError::current_dir)?;
    let mut args: Vec<OsString> = env::args_os().skip(1).collect();
    args.push(OsString::from(format!(
        "{LONG_FLAG_PREFIX}{ATTACH_CONSOLE_FLAG}"
    )));
    args.push(OsString::from(process::id().to_string()));

    let verb = wide_nul(OsStr::new(RUNAS_VERB));
    let file = wide_nul(exe.as_os_str());
    let parameters = command_line(&args);
    let directory = wide_nul(directory.as_os_str());
    let size = u32::try_from(mem::size_of::<SHELLEXECUTEINFOW>())
        .map_err(|source| CliError::elevation_launch(io::Error::other(source)))?;
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: verb.as_ptr(),
        lpFile: file.as_ptr(),
        lpParameters: parameters.as_ptr(),
        lpDirectory: directory.as_ptr(),
        // The elevated copy gets a console of its own, which it leaves as soon
        // as it attaches to this one, so that console stays hidden.
        nShow: SW_HIDE,
        ..Default::default()
    };
    // SAFETY: `info` is a `SHELLEXECUTEINFOW` with `cbSize` set, and every
    // string it points to is a NUL-terminated wide string that lives until
    // the call returns.
    if unsafe { ShellExecuteExW(&raw mut info) } == FALSE {
        let error = io::Error::last_os_error();
        return Err(
            if error
                .raw_os_error()
                .and_then(|code| u32::try_from(code).ok())
                == Some(ERROR_CANCELLED)
            {
                CliError::elevation_declined()
            } else {
                CliError::elevation_launch(error)
            },
        );
    }
    if info.hProcess.is_null() {
        return Err(CliError::elevation_no_process());
    }
    // SAFETY: `SEE_MASK_NOCLOSEPROCESS` hands the process handle to the
    // caller, so nothing else owns it. `OwnedHandle` closes it when dropped.
    let elevated = unsafe { OwnedHandle::from_raw_handle(info.hProcess) };

    // SAFETY: `elevated` is an open process handle.
    if unsafe { WaitForSingleObject(elevated.as_raw_handle(), INFINITE) } == WAIT_FAILED {
        return Err(CliError::elevation_wait(io::Error::last_os_error()));
    }
    let mut code = 0;
    // SAFETY: `elevated` is an open process handle, and `code` is a valid
    // place for its exit code.
    if unsafe { GetExitCodeProcess(elevated.as_raw_handle(), &raw mut code) } == FALSE {
        return Err(CliError::elevation_wait(io::Error::last_os_error()));
    }
    // Exit codes above 255, such as those of a crashed process, cannot be
    // passed on as they are, so they become a plain failure.
    Ok(u8::try_from(code).map_or(ExitCode::FAILURE, ExitCode::from))
}

/// Moves this process from its own console to the console of `parent`, and
/// points standard output and standard error at it.
pub(crate) fn attach_console(parent: u32) -> CliResult<()> {
    // SAFETY: `FreeConsole` takes no arguments, and leaving this process's own
    // console affects nothing else.
    if unsafe { FreeConsole() } == FALSE {
        return Err(CliError::console_attach(parent, io::Error::last_os_error()));
    }
    // SAFETY: `AttachConsole` takes a plain process ID and fails cleanly if
    // that process has no console or cannot be reached.
    if unsafe { AttachConsole(parent) } == FALSE {
        return Err(CliError::console_attach(parent, io::Error::last_os_error()));
    }
    // Reading is needed too: the standard library checks the console's mode
    // before writing, and that check needs read access.
    let console = OpenOptions::new()
        .read(true)
        .write(true)
        .open(CONSOLE_OUTPUT)
        .map_err(|source| CliError::console_attach(parent, source))?;
    // The handle stays open for the rest of the process, because standard
    // output and standard error use it from here on.
    let console = console.into_raw_handle();
    for stream in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
        // SAFETY: `console` is an open console handle that is never closed.
        if unsafe { SetStdHandle(stream, console) } == FALSE {
            return Err(CliError::console_attach(parent, io::Error::last_os_error()));
        }
    }
    Ok(())
}
