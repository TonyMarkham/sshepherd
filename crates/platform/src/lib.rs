//! The native SSH agent backend for each operating system, chosen when the
//! crate is built, and the operating system's own OpenSSH programs:
//! [`SshKeygen`] for making keys and [`SshAdd`] for adding them to the agent. [`NativeBackend`] names the backend for the target being built, so
//! callers never need their own `cfg` checks.

#![deny(missing_docs)]

mod backend;
mod error;
pub(crate) mod openssh;
mod operation;
#[cfg(test)]
mod tests;

pub use crate::{
    error::{Error, Result},
    openssh::{SshAdd, SshKeygen},
    operation::Operation,
};

#[cfg(target_os = "linux")]
pub use crate::backend::{LinuxBackend, NativeBackend};
#[cfg(target_os = "macos")]
pub use crate::backend::{MacosBackend, NativeBackend};
#[cfg(windows)]
pub use crate::backend::{
    NativeBackend, WindowsBackend,
    windows_backend::{IDENTITY_AGENT_PATH, INSTALL_HINT},
    windows_detection::is_native_pipe,
    windows_file_access::copy_file_access,
};
