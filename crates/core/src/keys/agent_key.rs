use crate::{KeyFingerprint, protocol::WireReader};

use std::fmt::{Display, Formatter, Result as FmtResult};

/// The words shown in place of a key type the agent's key data does not
/// name.
const UNKNOWN_ALGORITHM_LABEL: &str = "unknown type";

/// A public key the SSH agent holds.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AgentKey {
    /// The key type, such as `ssh-ed25519`, read from the start of the key
    /// data. `None` when the key data does not start with one.
    pub algorithm: Option<String>,
    /// The key's SHA-256 fingerprint.
    pub fingerprint: KeyFingerprint,
    /// The comment the key was added with, often `user@host`. Bytes that are
    /// not UTF-8 are replaced with U+FFFD.
    pub comment: String,
    /// The public key in its wire encoding, as the agent sent it.
    pub blob: Vec<u8>,
}

impl AgentKey {
    /// Builds a key from its public key in wire encoding and its comment, as
    /// one entry of an agent's identities answer holds them.
    #[must_use]
    pub fn from_wire(blob: &[u8], comment: &[u8]) -> Self {
        // A public key's wire encoding starts with its type as a string, as
        // section 6.6 of RFC 4253 defines.
        let algorithm = WireReader::new(blob)
            .read_string()
            .map(|name| String::from_utf8_lossy(name).into_owned());
        Self {
            algorithm,
            fingerprint: KeyFingerprint::of(blob),
            comment: String::from_utf8_lossy(comment).into_owned(),
            blob: blob.to_vec(),
        }
    }
}

impl Display for AgentKey {
    /// Shows the key the way `ssh-add -l` does, without the key size:
    /// fingerprint, comment, then the type in parentheses.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        let algorithm = self.algorithm.as_deref().unwrap_or(UNKNOWN_ALGORITHM_LABEL);
        if self.comment.is_empty() {
            write!(formatter, "{} ({algorithm})", self.fingerprint)
        } else {
            write!(
                formatter,
                "{} {} ({algorithm})",
                self.fingerprint, self.comment
            )
        }
    }
}
