use crate::{
    KeyFingerprint,
    error::{Error as CoreError, Result as CoreResult},
};

use base64ct::{Base64, Encoding};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// The extension OpenSSH gives a public key file, next to its private key.
pub(crate) const PUBLIC_KEY_EXTENSION: &str = "pub";

/// What goes between a file name and its extension.
const EXTENSION_SEPARATOR: &str = ".";

/// How many whitespace-separated fields a public key line is split into: the
/// key type, the key data, and the comment, which may itself hold spaces.
const LINE_FIELDS: usize = 3;

/// A public key file, such as `~/.ssh/id_ed25519.pub`, in OpenSSH's
/// one-line format: the key type, the base64 key data, then an optional
/// comment.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PublicKeyFile {
    /// The `.pub` file.
    pub path: PathBuf,
    /// The private key file beside it, which is the same path without
    /// `.pub`, when that file exists.
    pub private_key: Option<PathBuf>,
    /// The key type named at the start of the line, such as `ssh-ed25519`.
    pub algorithm: String,
    /// The key's SHA-256 fingerprint.
    pub fingerprint: KeyFingerprint,
    /// The comment after the key data, often `user@host`. Empty when the
    /// line has none.
    pub comment: String,
    /// The public key in its wire encoding, decoded from the base64.
    pub blob: Vec<u8>,
}

impl PublicKeyFile {
    /// The public key file for `path`, which may name either half of a key
    /// pair: a `.pub` path is returned as it is, and a private key path gets
    /// `.pub` added, the way `ssh-keygen` names the pair.
    #[must_use]
    pub fn path_for(path: &Path) -> PathBuf {
        if path
            .extension()
            .is_some_and(|extension| extension == PUBLIC_KEY_EXTENSION)
        {
            return path.to_path_buf();
        }
        let mut public = path.as_os_str().to_owned();
        public.push(EXTENSION_SEPARATOR);
        public.push(PUBLIC_KEY_EXTENSION);
        PathBuf::from(public)
    }

    /// The private key file for `path`, which may name either half of a key
    /// pair: a `.pub` path loses its `.pub`, and any other path is returned
    /// as it is.
    #[must_use]
    pub fn private_key_path_for(path: &Path) -> PathBuf {
        if path
            .extension()
            .is_some_and(|extension| extension == PUBLIC_KEY_EXTENSION)
            && let Some(stem) = path.file_stem()
        {
            return path.with_file_name(stem);
        }
        path.to_path_buf()
    }

    /// Reads and parses the public key file at `path`.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read, or if it is not a public
    /// key in OpenSSH's one-line format.
    pub fn read(path: &Path) -> CoreResult<Self> {
        let text = fs::read_to_string(path)
            .map_err(|source| CoreError::key_file_read(path.to_path_buf(), source))?;
        Self::parse(path, &text)
    }

    /// Parses `text` as the contents of the public key file at `path`. The
    /// private key beside `path` is looked for on disk.
    ///
    /// # Errors
    ///
    /// Returns an error if `text` is not a public key in OpenSSH's one-line
    /// format.
    pub fn parse(path: &Path, text: &str) -> CoreResult<Self> {
        let malformed = || CoreError::key_file_malformed(path.to_path_buf());
        let line = text
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .ok_or_else(malformed)?;
        let mut fields = line.splitn(LINE_FIELDS, char::is_whitespace);
        let algorithm = fields.next().ok_or_else(malformed)?;
        let encoded = fields.next().ok_or_else(malformed)?;
        let comment = fields.next().unwrap_or_default().trim();
        let blob = Base64::decode_vec(encoded).map_err(|_| malformed())?;
        // The private key is the same path without `.pub`.
        let private_key = path
            .file_stem()
            .map(|stem| path.with_file_name(stem))
            .filter(|private_key| private_key.is_file());
        Ok(Self {
            path: path.to_path_buf(),
            private_key,
            algorithm: algorithm.to_owned(),
            fingerprint: KeyFingerprint::of(&blob),
            comment: comment.to_owned(),
            blob,
        })
    }
}
