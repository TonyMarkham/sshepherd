use crate::{error::Result as PlatformResult, openssh::system_program::SystemProgram};

use sshepherd_core::KeyType;

use std::{path::Path, process::Command};

/// The name of OpenSSH's key-making program.
pub(crate) const PROGRAM_NAME: &str = "ssh-keygen";

/// The `ssh-keygen` option that names the kind of key to make.
pub(crate) const TYPE_OPTION: &str = "-t";

/// The `ssh-keygen` option that names the private key file to write. The
/// public key goes beside it, with `.pub` added.
pub(crate) const FILE_OPTION: &str = "-f";

/// The `ssh-keygen` option that sets the comment stored with the key.
pub(crate) const COMMENT_OPTION: &str = "-C";

/// The operating system's own `ssh-keygen`. On Windows that is the copy in
/// `System32\OpenSSH`, found by its full path, so a copy from Git for Windows
/// earlier on the `PATH` is never run. Elsewhere it is the copy on the
/// `PATH`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshKeygen {
    /// The program to run.
    program: SystemProgram,
}

impl SshKeygen {
    /// The operating system's own `ssh-keygen`. Whether it is installed is
    /// found out when it is run.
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

    /// Makes a new key pair of `key_type`: the private key at `path` and the
    /// public key beside it, with `.pub` added. `comment` is stored with the
    /// key; without one, `ssh-keygen` uses the user and computer name.
    ///
    /// `ssh-keygen` shares this terminal, so it asks for the key's passphrase
    /// itself and prints what it made. It asks before writing over a file
    /// that is already there.
    ///
    /// # Errors
    ///
    /// Returns an error if `ssh-keygen` is not installed, cannot be started,
    /// or stops with a failure.
    pub fn generate(
        &self,
        key_type: KeyType,
        path: &Path,
        comment: Option<&str>,
    ) -> PlatformResult<()> {
        self.program.run(self.command(key_type, path, comment))
    }

    /// The `ssh-keygen` command line that [`SshKeygen::generate`] runs.
    pub(crate) fn command(&self, key_type: KeyType, path: &Path, comment: Option<&str>) -> Command {
        let mut command = self.program.command();
        command
            .arg(TYPE_OPTION)
            .arg(key_type.ssh_keygen_name())
            .arg(FILE_OPTION)
            .arg(path);
        if let Some(comment) = comment {
            command.arg(COMMENT_OPTION).arg(comment);
        }
        command
    }
}
