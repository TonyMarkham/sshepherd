use crate::error::{Error as CliError, Result as CliResult};

use sshepherd_core::{KeyType, PublicKeyFile};

use std::{
    fs::DirBuilder,
    path::{Component, Path, PathBuf},
};

/// The permissions a new `.ssh` folder gets off Windows: only its owner may
/// read, write or enter it, which OpenSSH's `ssh` checks for. On Windows the
/// folder takes its permissions from the home folder instead.
#[cfg(unix)]
const SSH_FOLDER_MODE: u32 = 0o700;

/// Where `keys generate` writes a new key pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NewKeyPath {
    /// The private key file. The public key goes beside it, with `.pub`
    /// added.
    private_key: PathBuf,
    /// The `.ssh` folder, when the key goes in it, so the folder can be made
    /// first if it is missing. `None` for a path given in full, whose folder
    /// must already exist.
    ssh_folder: Option<PathBuf>,
}

impl NewKeyPath {
    /// Works out where a new key of `key_type` goes. A plain file `name`,
    /// such as `github`, goes in `ssh_folder`; a `name` with a folder in it is
    /// used as given; with no `name`, the key gets the file name
    /// `ssh-keygen` suggests for its type, such as `id_ed25519`, in
    /// `ssh_folder`.
    ///
    /// # Errors
    ///
    /// Returns an error if `name` ends in `.pub`, since it names the private
    /// key, or if the key belongs in `ssh_folder` and the home folder, and so
    /// `ssh_folder`, is unknown.
    pub(crate) fn resolve(
        name: Option<&Path>,
        key_type: KeyType,
        ssh_folder: Option<&Path>,
    ) -> CliResult<Self> {
        let name = name.unwrap_or_else(|| Path::new(key_type.default_file_name()));
        if PublicKeyFile::path_for(name) == name {
            return Err(CliError::key_name_is_public(name.to_path_buf()));
        }
        if !is_plain_name(name) {
            return Ok(Self {
                private_key: name.to_path_buf(),
                ssh_folder: None,
            });
        }
        let ssh_folder = ssh_folder.ok_or_else(CliError::key_folder_unknown)?;
        Ok(Self {
            private_key: ssh_folder.join(name),
            ssh_folder: Some(ssh_folder.to_path_buf()),
        })
    }

    /// The private key file.
    pub(crate) fn private_key(&self) -> &Path {
        &self.private_key
    }

    /// The public key file, beside the private key with `.pub` added.
    pub(crate) fn public_key(&self) -> PathBuf {
        PublicKeyFile::path_for(&self.private_key)
    }

    /// Checks that neither key file is there yet, so making the key writes
    /// over nothing.
    ///
    /// # Errors
    ///
    /// Returns an error naming the first file that is already there, or one
    /// whose presence could not be checked.
    pub(crate) fn ensure_free(&self) -> CliResult<()> {
        for path in [self.private_key.clone(), self.public_key()] {
            let exists = path
                .try_exists()
                .map_err(|source| CliError::key_path_check(path.clone(), source))?;
            if exists {
                return Err(CliError::key_file_exists(path));
            }
        }
        Ok(())
    }

    /// Makes the `.ssh` folder if the key goes in it and it is missing.
    ///
    /// # Errors
    ///
    /// Returns an error if the folder cannot be made.
    pub(crate) fn create_folder(&self) -> CliResult<()> {
        let Some(ssh_folder) = &self.ssh_folder else {
            return Ok(());
        };
        let mut builder = DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, SSH_FOLDER_MODE);
        builder
            .create(ssh_folder)
            .map_err(|source| CliError::key_folder_create(ssh_folder.clone(), source))
    }
}

/// Whether `name` is a bare file name, with no folder in it.
fn is_plain_name(name: &Path) -> bool {
    let mut components = name.components();
    matches!(
        (components.next(), components.next()),
        (Some(Component::Normal(_)), None)
    )
}
