use crate::error::{Error as PlatformError, Result as PlatformResult};

#[cfg(windows)]
use std::env::{self, consts::EXE_SUFFIX};
use std::{io::ErrorKind, path::PathBuf, process::Command};

/// The environment variable holding the Windows folder, usually
/// `C:\Windows`.
#[cfg(windows)]
const SYSTEM_ROOT_VARIABLE: &str = "SystemRoot";

/// The folders under the Windows folder where the OpenSSH Client optional
/// feature installs its programs.
#[cfg(windows)]
pub(crate) const OPENSSH_FOLDERS: [&str; 2] = ["System32", "OpenSSH"];

/// One of the operating system's own OpenSSH programs, such as `ssh-keygen`.
///
/// On Windows that is the copy in `System32\OpenSSH`, found by its full path
/// rather than on the `PATH`, because Git for Windows can put its own copies
/// first on the `PATH`. Those copies do not set Windows file permissions the
/// way the Windows `ssh` expects, and cannot reach the Windows agent.
/// Elsewhere it is the copy on the `PATH`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SystemProgram {
    /// The program's name without any extension, such as `ssh-keygen`.
    name: &'static str,
    /// What is run: a full path on Windows, the bare name elsewhere.
    path: PathBuf,
}

impl SystemProgram {
    /// The Windows copy of `name`, in `System32\OpenSSH` under the Windows
    /// folder. Whether it is there is found out when it is run.
    ///
    /// # Errors
    ///
    /// Returns an error if the `SystemRoot` variable that names the Windows
    /// folder is not set.
    #[cfg(windows)]
    pub(crate) fn locate(name: &'static str) -> PlatformResult<Self> {
        let mut path = env::var_os(SYSTEM_ROOT_VARIABLE)
            .map(PathBuf::from)
            .ok_or_else(|| PlatformError::system_root_unknown(SYSTEM_ROOT_VARIABLE, name))?;
        path.extend(OPENSSH_FOLDERS);
        path.push(format!("{name}{EXE_SUFFIX}"));
        Ok(Self { name, path })
    }

    /// The copy of `name` on the `PATH`. Whether there is one is found out
    /// when it is run.
    ///
    /// # Errors
    ///
    /// Never fails off Windows. It returns a `Result` so callers are the same
    /// on every platform.
    #[cfg(not(windows))]
    pub(crate) fn locate(name: &'static str) -> PlatformResult<Self> {
        Ok(Self {
            name,
            path: PathBuf::from(name),
        })
    }

    /// What is run: a full path on Windows, the bare name elsewhere.
    #[cfg(windows)]
    pub(crate) fn path(&self) -> &std::path::Path {
        &self.path
    }

    /// A command line that runs this program, with nothing added yet. It
    /// shares sshepherd's terminal, so the program can ask its own questions.
    pub(crate) fn command(&self) -> Command {
        Command::new(&self.path)
    }

    /// Runs `command`, made by [`SystemProgram::command`], and waits for it.
    ///
    /// # Errors
    ///
    /// Returns an error if the program is not installed, cannot be started,
    /// or stops with a failure.
    pub(crate) fn run(&self, mut command: Command) -> PlatformResult<()> {
        let status = command.status().map_err(|source| match source.kind() {
            ErrorKind::NotFound => PlatformError::program_missing(self.path.clone()),
            _ => PlatformError::program_launch(self.path.clone(), source),
        })?;
        if status.success() {
            Ok(())
        } else {
            Err(PlatformError::program_failed(self.name, status))
        }
    }
}
