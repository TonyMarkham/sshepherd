//! Running one command with administrator rights.
//!
//! On Windows, `--elevate` relaunches sshepherd through a UAC prompt and
//! waits for it. The elevated copy attaches to the console of the copy that
//! started it, so its output appears in the same terminal, and its exit code
//! becomes this process's exit code. Other platforms do not support
//! `--elevate` yet.

#[cfg(windows)]
pub(crate) mod command_line;
#[cfg(not(windows))]
mod unsupported_elevation;
#[cfg(windows)]
mod windows_elevation;

#[cfg(windows)]
pub(crate) use crate::elevation::windows_elevation::{
    attach_console, is_elevated, relaunch_elevated,
};

#[cfg(not(windows))]
pub(crate) use crate::elevation::unsupported_elevation::{
    attach_console, is_elevated, relaunch_elevated,
};
