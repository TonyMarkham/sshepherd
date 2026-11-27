use std::fmt::{Display, Formatter, Result as FmtResult};

/// The word shown for [`StartupType::Disabled`].
const DISABLED_LABEL: &str = "disabled";

/// The word shown for [`StartupType::Manual`].
const MANUAL_LABEL: &str = "manual";

/// The word shown for [`StartupType::Automatic`].
const AUTOMATIC_LABEL: &str = "automatic";

/// Whether, and when, an installed agent is allowed to start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StartupType {
    /// The agent cannot start, not even when asked, until it is enabled. On
    /// Windows the agent's service is set to this out of the box.
    Disabled,
    /// The agent starts only when asked.
    Manual,
    /// The agent starts by itself, at login or boot.
    Automatic,
}

impl Display for StartupType {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str(match self {
            Self::Disabled => DISABLED_LABEL,
            Self::Manual => MANUAL_LABEL,
            Self::Automatic => AUTOMATIC_LABEL,
        })
    }
}
