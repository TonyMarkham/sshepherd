use crate::{
    PublicKeyFile,
    error::{Error as CoreError, Result as CoreResult},
    keys::public_key_file::PUBLIC_KEY_EXTENSION,
};

use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

/// The folder, inside the user's home folder, where OpenSSH keeps keys and
/// settings on every platform.
const SSH_DIRECTORY_NAME: &str = ".ssh";

/// The public key files found in one folder, and the `.pub` files there that
/// could not be read.
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct KeyFileScan {
    /// The public key files that were read, sorted by path.
    pub files: Vec<PublicKeyFile>,
    /// One error for each `.pub` file that could not be read or parsed.
    pub problems: Vec<CoreError>,
}

impl KeyFileScan {
    /// The user's `.ssh` folder, or `None` when the home folder is unknown.
    #[must_use]
    pub fn default_directory() -> Option<PathBuf> {
        env::home_dir().map(|home| home.join(SSH_DIRECTORY_NAME))
    }

    /// Reads every `.pub` file directly inside `directory`. A folder that
    /// does not exist holds no keys, so it gives an empty scan.
    ///
    /// # Errors
    ///
    /// Returns an error if `directory` exists but cannot be listed. Files
    /// that fail to read are reported in [`KeyFileScan::problems`] instead.
    pub fn of(directory: &Path) -> CoreResult<Self> {
        let entries = match fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(source) => {
                return Err(CoreError::key_directory_read(
                    directory.to_path_buf(),
                    source,
                ));
            }
        };
        let mut paths = Vec::new();
        for entry in entries {
            let path = entry
                .map_err(|source| CoreError::key_directory_read(directory.to_path_buf(), source))?
                .path();
            if path.is_file()
                && path
                    .extension()
                    .is_some_and(|extension| extension == PUBLIC_KEY_EXTENSION)
            {
                paths.push(path);
            }
        }
        paths.sort();
        let mut scan = Self::default();
        for path in paths {
            match PublicKeyFile::read(&path) {
                Ok(file) => scan.files.push(file),
                Err(problem) => scan.problems.push(problem),
            }
        }
        Ok(scan)
    }
}
