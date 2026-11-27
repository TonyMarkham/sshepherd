use crate::error::{Error as CliError, Result as CliResult};

use sshepherd_core::{KeyFileScan, KeyFingerprint, PublicKeyFile};

use std::{
    convert::Infallible,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    str::FromStr,
};

/// A key named on the command line, either by its fingerprint or by one of
/// its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum KeyArgument {
    /// A fingerprint, such as `SHA256:KJMAnxj6…`, as `keys list` shows it.
    Fingerprint(KeyFingerprint),
    /// A key file: the private key or its `.pub`.
    File(PathBuf),
}

impl KeyArgument {
    /// The fingerprint of the key this names. A file is read through its
    /// `.pub`, because only the public half is needed.
    pub(crate) fn fingerprint(&self) -> CliResult<KeyFingerprint> {
        match self {
            Self::Fingerprint(fingerprint) => Ok(fingerprint.clone()),
            Self::File(path) => {
                Ok(PublicKeyFile::read(&PublicKeyFile::path_for(path))?.fingerprint)
            }
        }
    }

    /// The private key file of the key this names. A file names the private
    /// key, or its `.pub` beside it. A fingerprint names the key file in
    /// `ssh_folder` that has it.
    ///
    /// # Errors
    ///
    /// Returns an error if there is no private key file to be found: the file
    /// is missing, no key file in `ssh_folder` has the fingerprint, or the
    /// home folder, and so `ssh_folder`, is unknown.
    pub(crate) fn private_key(&self, ssh_folder: Option<&Path>) -> CliResult<PathBuf> {
        let private_key = match self {
            Self::File(path) => PublicKeyFile::private_key_path_for(path),
            Self::Fingerprint(fingerprint) => {
                let ssh_folder = ssh_folder.ok_or_else(CliError::key_folder_unknown)?;
                let file = KeyFileScan::of(ssh_folder)?
                    .files
                    .into_iter()
                    .find(|file| file.fingerprint == *fingerprint)
                    .ok_or_else(|| {
                        CliError::fingerprint_not_on_disk(
                            fingerprint.clone(),
                            ssh_folder.to_path_buf(),
                        )
                    })?;
                PublicKeyFile::private_key_path_for(&file.path)
            }
        };
        match fs::metadata(&private_key) {
            Ok(metadata) if metadata.is_file() => Ok(private_key),
            Ok(_) => Err(CliError::private_key_missing(private_key)),
            Err(source) if source.kind() == ErrorKind::NotFound => {
                Err(CliError::private_key_missing(private_key))
            }
            Err(source) => Err(CliError::key_path_check(private_key, source)),
        }
    }
}

impl FromStr for KeyArgument {
    type Err = Infallible;

    /// Text that reads as a fingerprint is one, and anything else is taken as
    /// a path.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(text
            .parse::<KeyFingerprint>()
            .map_or_else(|_| Self::File(PathBuf::from(text)), Self::Fingerprint))
    }
}
