use crate::error::{Error as CliError, Result as CliResult};

use std::ffi::OsStr;

/// The variable `env` sets, which `ssh` and `ssh-add` read to find the agent.
const AUTH_SOCK_VARIABLE: &str = "SSH_AUTH_SOCK";

/// `--shell`'s name for bash.
const BASH_NAME: &str = "bash";

/// `--shell`'s name for zsh.
const ZSH_NAME: &str = "zsh";

/// `--shell`'s name for fish.
const FISH_NAME: &str = "fish";

/// `--shell`'s name for PowerShell.
const POWERSHELL_NAME: &str = "powershell";

/// What opens and closes a quoted value in every shell `env` writes for.
const SINGLE_QUOTE: char = '\'';

/// The backslash, which fish reads as an escape inside single quotes.
const BACKSLASH: char = '\\';

/// A single quote inside a PowerShell single-quoted string: two of them.
const POWERSHELL_QUOTE: &str = "''";

/// A single quote inside a POSIX single-quoted string: close the quotes, an
/// escaped quote, then open them again.
const POSIX_QUOTE: &str = r"'\''";

/// A single quote inside a fish single-quoted string.
const FISH_QUOTE: &str = r"\'";

/// A backslash inside a fish single-quoted string.
const FISH_BACKSLASH: &str = r"\\";

/// The shells `env` writes code for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EnvShell {
    /// bash, including Git Bash.
    Bash,
    /// zsh.
    Zsh,
    /// fish.
    Fish,
    /// Windows PowerShell and PowerShell 7.
    PowerShell,
}

impl EnvShell {
    /// The shell `--shell` names. Names are matched exactly, so `Fish` is
    /// refused.
    ///
    /// # Errors
    ///
    /// Returns [`CliError::UnknownShell`] for any other name.
    pub(crate) fn parse(name: &str) -> CliResult<Self> {
        match name {
            BASH_NAME => Ok(Self::Bash),
            ZSH_NAME => Ok(Self::Zsh),
            FISH_NAME => Ok(Self::Fish),
            POWERSHELL_NAME => Ok(Self::PowerShell),
            _ => Err(CliError::unknown_shell(name.to_owned())),
        }
    }

    /// The shell to write for without `--shell`: bash in Git Bash, which
    /// sets `MSYSTEM` to a name such as `MINGW64`, and PowerShell anywhere
    /// else. An empty `msystem` counts as unset.
    pub(crate) fn current(msystem: Option<&OsStr>) -> Self {
        if msystem.is_some_and(|value| !value.is_empty()) {
            Self::Bash
        } else {
            Self::PowerShell
        }
    }

    /// One line of this shell's code that sets `SSH_AUTH_SOCK` to `value`,
    /// single-quoted, with whatever this shell needs escaped inside single
    /// quotes escaped.
    pub(crate) fn set_line(self, value: &str) -> String {
        match self {
            Self::PowerShell => {
                let quoted = value.replace(SINGLE_QUOTE, POWERSHELL_QUOTE);
                format!("$env:{AUTH_SOCK_VARIABLE} = '{quoted}'")
            }
            Self::Bash | Self::Zsh => {
                let quoted = value.replace(SINGLE_QUOTE, POSIX_QUOTE);
                format!("export {AUTH_SOCK_VARIABLE}='{quoted}'")
            }
            Self::Fish => {
                let quoted = value
                    .replace(BACKSLASH, FISH_BACKSLASH)
                    .replace(SINGLE_QUOTE, FISH_QUOTE);
                format!("set -gx {AUTH_SOCK_VARIABLE} '{quoted}'")
            }
        }
    }
}
