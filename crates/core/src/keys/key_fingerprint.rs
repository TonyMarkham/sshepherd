use crate::error::Error as CoreError;

use base64ct::{Base64Unpadded, Encoding};
use sha2::{Digest, Sha256};
use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    str::FromStr,
};

/// What a SHA-256 fingerprint starts with, as OpenSSH's `ssh-keygen -l` and
/// `ssh-add -l` print it.
const SHA256_PREFIX: &str = "SHA256:";

/// A public key's SHA-256 fingerprint, in OpenSSH's format: `SHA256:`
/// followed by the unpadded base64 of the hash of the key's wire encoding.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyFingerprint(String);

impl KeyFingerprint {
    /// The fingerprint of the public key whose wire encoding is `blob`.
    #[must_use]
    pub fn of(blob: &[u8]) -> Self {
        let hash = Sha256::digest(blob);
        let encoded = Base64Unpadded::encode_string(hash.as_slice());
        Self(format!("{SHA256_PREFIX}{encoded}"))
    }

    /// The fingerprint as text, such as `SHA256:KJMAnxj6…`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for KeyFingerprint {
    type Err = CoreError;

    /// Reads a fingerprint as `ssh-add -l` and `sshepherd keys list` print
    /// it: `SHA256:` and the unpadded base64 of a SHA-256 hash.
    ///
    /// # Errors
    ///
    /// Returns an error if `text` lacks the prefix, or if the rest is not the
    /// base64 of exactly one SHA-256 hash.
    #[track_caller]
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let is_hash = text
            .strip_prefix(SHA256_PREFIX)
            .and_then(|encoded| Base64Unpadded::decode_vec(encoded).ok())
            .is_some_and(|hash| hash.len() == Sha256::output_size());
        if is_hash {
            Ok(Self(text.to_owned()))
        } else {
            Err(CoreError::fingerprint_malformed(text.to_owned()))
        }
    }
}

impl Display for KeyFingerprint {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str(&self.0)
    }
}
