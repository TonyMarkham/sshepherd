/// The name `ssh-keygen -t` takes for an Ed25519 key.
const ED25519_NAME: &str = "ed25519";

/// The name `ssh-keygen -t` takes for an RSA key.
const RSA_NAME: &str = "rsa";

/// The name `ssh-keygen -t` takes for an ECDSA key.
const ECDSA_NAME: &str = "ecdsa";

/// The file name `ssh-keygen` suggests for an Ed25519 key.
const ED25519_FILE_NAME: &str = "id_ed25519";

/// The file name `ssh-keygen` suggests for an RSA key.
const RSA_FILE_NAME: &str = "id_rsa";

/// The file name `ssh-keygen` suggests for an ECDSA key.
const ECDSA_FILE_NAME: &str = "id_ecdsa";

/// A kind of key `ssh-keygen` can make. Each is made at `ssh-keygen`'s own
/// default size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum KeyType {
    /// An Ed25519 key: short, fast, and accepted almost everywhere.
    #[default]
    Ed25519,
    /// An RSA key, for servers too old to accept Ed25519.
    Rsa,
    /// An ECDSA key, for servers that ask for one.
    Ecdsa,
}

impl KeyType {
    /// The name `ssh-keygen -t` takes for this kind of key.
    #[must_use]
    pub const fn ssh_keygen_name(self) -> &'static str {
        match self {
            Self::Ed25519 => ED25519_NAME,
            Self::Rsa => RSA_NAME,
            Self::Ecdsa => ECDSA_NAME,
        }
    }

    /// The file name `ssh-keygen` suggests for this kind of key, which is
    /// also a name `ssh` tries on its own when no key is configured.
    #[must_use]
    pub const fn default_file_name(self) -> &'static str {
        match self {
            Self::Ed25519 => ED25519_FILE_NAME,
            Self::Rsa => RSA_FILE_NAME,
            Self::Ecdsa => ECDSA_FILE_NAME,
        }
    }
}
