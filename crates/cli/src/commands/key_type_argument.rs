use sshepherd_core::KeyType;

use clap::ValueEnum;

/// The kind of key `keys generate` makes, as typed after `--type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum KeyTypeArgument {
    /// Short, fast, and accepted almost everywhere: the one to pick unless a
    /// server asks for another.
    Ed25519,
    /// For servers too old to accept ed25519.
    Rsa,
    /// For servers that ask for an ECDSA key.
    Ecdsa,
}

impl From<KeyTypeArgument> for KeyType {
    fn from(argument: KeyTypeArgument) -> Self {
        match argument {
            KeyTypeArgument::Ed25519 => Self::Ed25519,
            KeyTypeArgument::Rsa => Self::Rsa,
            KeyTypeArgument::Ecdsa => Self::Ecdsa,
        }
    }
}
