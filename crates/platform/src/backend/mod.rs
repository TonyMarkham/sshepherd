//! One agent backend per operating system. Only the backend for the target
//! being built is compiled, and [`NativeBackend`] names it.

#[cfg(target_os = "linux")]
mod linux_backend;
#[cfg(target_os = "macos")]
mod macos_backend;
#[cfg(windows)]
pub(crate) mod windows_backend;
#[cfg(windows)]
pub(crate) mod windows_detection;

#[cfg(target_os = "linux")]
pub use crate::backend::linux_backend::{LinuxBackend, LinuxBackend as NativeBackend};
#[cfg(target_os = "macos")]
pub use crate::backend::macos_backend::{MacosBackend, MacosBackend as NativeBackend};
#[cfg(windows)]
pub use crate::backend::windows_backend::{WindowsBackend, WindowsBackend as NativeBackend};
