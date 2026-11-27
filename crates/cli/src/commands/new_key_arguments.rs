use crate::commands::key_type_argument::KeyTypeArgument;

use clap::Args;
use std::path::PathBuf;

/// What `keys generate` and `keys add-new` take to make a new key pair.
#[derive(Debug, Clone, PartialEq, Eq, Args)]
pub(crate) struct NewKeyArguments {
    /// The new key's file name. A plain name, such as `github`, goes in your
    /// .ssh folder; a path is used as given. Without one, the key gets the
    /// usual name for its type, such as id_ed25519.
    pub(crate) name: Option<PathBuf>,
    /// The kind of key to make.
    #[arg(long = "type", value_enum, default_value_t = KeyTypeArgument::Ed25519)]
    pub(crate) key_type: KeyTypeArgument,
    /// A label stored with the key, which `keys list` shows. Without one,
    /// ssh-keygen uses your user and computer name.
    #[arg(long)]
    pub(crate) comment: Option<String>,
}
