use crate::error::{Error as CliError, Result as CliResult};

use std::fmt::{Debug, Formatter, Result as FmtResult};
use zeroize::Zeroizing;

/// What `keys lock` asks for first.
const LOCK_PROMPT: &str = "Passphrase to lock the SSH agent: ";

/// What `keys lock` asks for second, to catch a typing mistake.
const CONFIRM_PROMPT: &str = "Type it again: ";

/// What `keys unlock` asks for.
const UNLOCK_PROMPT: &str = "Passphrase to unlock the SSH agent: ";

/// What a passphrase's `Debug` output shows in its place.
const DEBUG_PLACEHOLDER: &str = "Passphrase(..)";

/// A passphrase typed at the terminal. The terminal does not show it as it is
/// typed, its memory is wiped when it is dropped, and its `Debug` output
/// never includes it.
pub(crate) struct Passphrase(Zeroizing<String>);

impl Passphrase {
    /// Asks for a new passphrase twice, as `ssh-add -x` does, so a typing
    /// mistake cannot lock the agent with a passphrase nobody knows.
    ///
    /// # Errors
    ///
    /// Returns an error if the terminal cannot be read, or if the passphrase
    /// is refused by [`Passphrase::confirmed`].
    pub(crate) fn prompt_new() -> CliResult<Self> {
        let first = read(LOCK_PROMPT)?;
        let second = read(CONFIRM_PROMPT)?;
        Self::confirmed(first, &second)
    }

    /// Asks once for the passphrase the agent was locked with.
    ///
    /// # Errors
    ///
    /// Returns an error if the terminal cannot be read.
    pub(crate) fn prompt_existing() -> CliResult<Self> {
        read(UNLOCK_PROMPT).map(Self)
    }

    /// `first` as a new passphrase, if `second` repeats it.
    ///
    /// # Errors
    ///
    /// Returns an error if `first` is empty, since an empty passphrase locks
    /// out nobody, or if `second` differs from it.
    pub(crate) fn confirmed(first: Zeroizing<String>, second: &str) -> CliResult<Self> {
        if first.is_empty() {
            return Err(CliError::passphrase_empty());
        }
        if first.as_str() != second {
            return Err(CliError::passphrase_mismatch());
        }
        Ok(Self(first))
    }

    /// The passphrase's bytes, as the agent protocol sends them.
    pub(crate) fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl Debug for Passphrase {
    /// Names the type only, so a passphrase never reaches a log or an error.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str(DEBUG_PLACEHOLDER)
    }
}

/// Shows `prompt` and reads one line from the terminal without showing it.
fn read(prompt: &str) -> CliResult<Zeroizing<String>> {
    rpassword::prompt_password(prompt)
        .map(Zeroizing::new)
        .map_err(CliError::passphrase_read)
}
