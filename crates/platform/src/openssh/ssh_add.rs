use crate::{error::Result as PlatformResult, openssh::system_program::SystemProgram};

use sshepherd_core::Endpoint;

use std::{path::Path, process::Command};

/// The name of OpenSSH's program for adding keys to the agent.
pub(crate) const PROGRAM_NAME: &str = "ssh-add";

/// The environment variable OpenSSH's programs read to find the agent. The
/// Windows `ssh-add` reads it too, taking a named pipe's path, and falls back
/// to the Windows agent's pipe without it.
pub(crate) const AUTH_SOCK_VARIABLE: &str = "SSH_AUTH_SOCK";

/// The operating system's own `ssh-add`. On Windows that is the copy in
/// `System32\OpenSSH`, found by its full path, so a copy from Git for Windows
/// earlier on the `PATH` is never run. Elsewhere it is the copy on the
/// `PATH`.
///
/// `ssh-add` reads and decrypts the private key itself, asking for its
/// passphrase when it has one, so sshepherd never holds a private key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshAdd {
    /// The program to run.
    program: SystemProgram,
}

impl SshAdd {
    /// The operating system's own `ssh-add`. Whether it is installed is found
    /// out when it is run.
    ///
    /// # Errors
    ///
    /// Returns an error on Windows if the `SystemRoot` variable that names
    /// the Windows folder is not set.
    pub fn system() -> PlatformResult<Self> {
        Ok(Self {
            program: SystemProgram::locate(PROGRAM_NAME)?,
        })
    }

    /// Adds the private key at `private_key` to the agent at `endpoint`.
    ///
    /// `ssh-add` is pointed at `endpoint` through `SSH_AUTH_SOCK`, so the key
    /// goes to the agent sshepherd checked, even if the environment names
    /// another. It shares this terminal, so it asks for the key's passphrase
    /// itself and prints what it added.
    ///
    /// # Errors
    ///
    /// Returns an error if `ssh-add` is not installed, cannot be started, or
    /// stops with a failure, as it does for a wrong passphrase.
    pub fn add(&self, endpoint: &Endpoint, private_key: &Path) -> PlatformResult<()> {
        self.program.run(self.command(endpoint, private_key))
    }

    /// The `ssh-add` command line that [`SshAdd::add`] runs.
    pub(crate) fn command(&self, endpoint: &Endpoint, private_key: &Path) -> Command {
        let mut command = self.program.command();
        command
            .env(AUTH_SOCK_VARIABLE, endpoint.path())
            .arg(private_key);
        command
    }
}
