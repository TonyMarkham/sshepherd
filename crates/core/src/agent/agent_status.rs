use crate::{AgentState, StartupType};

use std::fmt::{Display, Formatter, Result as FmtResult};

/// The words shown for [`AgentStatus::NotInstalled`].
const NOT_INSTALLED_LABEL: &str = "not installed";

/// What the native SSH agent is doing, and whether it may start.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AgentStatus {
    /// The agent is not installed on this machine.
    NotInstalled,
    /// The agent is installed.
    Installed {
        /// Whether it is running.
        state: AgentState,
        /// Whether, and when, it may start.
        startup: StartupType,
    },
}

impl Display for AgentStatus {
    /// Shows, for example, `stopped (disabled)` or
    /// `running (automatic) at \\.\pipe\openssh-ssh-agent`.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::NotInstalled => formatter.write_str(NOT_INSTALLED_LABEL),
            Self::Installed {
                state: state @ AgentState::Running(endpoint),
                startup,
            } => write!(formatter, "{state} ({startup}) at {endpoint}"),
            Self::Installed { state, startup } => write!(formatter, "{state} ({startup})"),
        }
    }
}
