use sshepherd_core::{AgentKey, KeyFingerprint, PublicKeyFile};

use std::{
    collections::HashSet,
    fmt::{Display, Formatter, Result as FmtResult},
    path::PathBuf,
};

/// The status shown for a key the agent holds.
const IN_AGENT_LABEL: &str = "in agent";

/// The status shown for a key file the agent does not hold.
const NOT_IN_AGENT_LABEL: &str = "not in agent";

/// The width of the status column, so every key's fingerprint lines up. It
/// fits the longer of the two statuses.
const STATUS_WIDTH: usize = NOT_IN_AGENT_LABEL.len();

/// Shown in place of a file for a key the agent holds that matches no public
/// key file in the folder searched.
const AGENT_ONLY_LABEL: &str = "(no matching key file)";

/// The words shown in place of a key type the agent's key data does not
/// name.
const UNKNOWN_ALGORITHM_LABEL: &str = "unknown type";

/// One line of `keys list`: a key, whether the agent holds it, and the file
/// it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct KeyRow {
    /// Whether the agent holds the key.
    pub(crate) in_agent: bool,
    /// The key's SHA-256 fingerprint.
    pub(crate) fingerprint: KeyFingerprint,
    /// The key's comment, from its file when it has one, else from the agent.
    pub(crate) comment: String,
    /// The key type, such as `ssh-ed25519`.
    pub(crate) algorithm: String,
    /// The private key file, or the `.pub` file when there is no private key
    /// beside it. `None` for a key only the agent holds.
    pub(crate) file: Option<PathBuf>,
}

/// One row for each key file, marked with whether the agent holds it, then
/// one row for each key the agent holds that no file matches.
pub(crate) fn key_rows(files: &[PublicKeyFile], agent_keys: &[AgentKey]) -> Vec<KeyRow> {
    let held: HashSet<&KeyFingerprint> = agent_keys.iter().map(|key| &key.fingerprint).collect();
    let on_disk: HashSet<&KeyFingerprint> = files.iter().map(|file| &file.fingerprint).collect();
    let file_rows = files.iter().map(|file| KeyRow {
        in_agent: held.contains(&file.fingerprint),
        fingerprint: file.fingerprint.clone(),
        comment: file.comment.clone(),
        algorithm: file.algorithm.clone(),
        file: Some(
            file.private_key
                .clone()
                .unwrap_or_else(|| file.path.clone()),
        ),
    });
    let agent_only_rows = agent_keys
        .iter()
        .filter(|key| !on_disk.contains(&key.fingerprint))
        .map(|key| KeyRow {
            in_agent: true,
            fingerprint: key.fingerprint.clone(),
            comment: key.comment.clone(),
            algorithm: key
                .algorithm
                .clone()
                .unwrap_or_else(|| UNKNOWN_ALGORITHM_LABEL.to_owned()),
            file: None,
        });
    file_rows.chain(agent_only_rows).collect()
}

impl Display for KeyRow {
    /// Shows, for example,
    /// `in agent      SHA256:… me@host (ssh-ed25519)  C:\Users\me\.ssh\id_ed25519`.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        let status = if self.in_agent {
            IN_AGENT_LABEL
        } else {
            NOT_IN_AGENT_LABEL
        };
        write!(formatter, "{status:<STATUS_WIDTH$}  {}", self.fingerprint)?;
        if !self.comment.is_empty() {
            write!(formatter, " {}", self.comment)?;
        }
        write!(formatter, " ({})  ", self.algorithm)?;
        match &self.file {
            Some(file) => write!(formatter, "{}", file.display()),
            None => formatter.write_str(AGENT_ONLY_LABEL),
        }
    }
}
