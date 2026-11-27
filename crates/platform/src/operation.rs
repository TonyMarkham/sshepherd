use std::fmt::{Display, Formatter, Result as FmtResult};

/// The name shown for [`Operation::Status`].
const STATUS_NAME: &str = "status";

/// The name shown for [`Operation::Start`].
const START_NAME: &str = "start";

/// The name shown for [`Operation::Stop`].
const STOP_NAME: &str = "stop";

/// The name shown for [`Operation::Enable`].
const ENABLE_NAME: &str = "enable";

/// The name shown for [`Operation::Disable`].
const DISABLE_NAME: &str = "disable";

/// The name shown for [`Operation::SetAutostart`].
const SET_AUTOSTART_NAME: &str = "autostart";

/// An [`AgentBackend`](sshepherd_core::AgentBackend) operation, named in
/// errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Operation {
    /// [`AgentBackend::status`](sshepherd_core::AgentBackend::status).
    Status,
    /// [`AgentBackend::start`](sshepherd_core::AgentBackend::start).
    Start,
    /// [`AgentBackend::stop`](sshepherd_core::AgentBackend::stop).
    Stop,
    /// [`AgentBackend::enable`](sshepherd_core::AgentBackend::enable).
    Enable,
    /// [`AgentBackend::disable`](sshepherd_core::AgentBackend::disable).
    Disable,
    /// [`AgentBackend::set_autostart`](sshepherd_core::AgentBackend::set_autostart).
    SetAutostart,
}

impl Display for Operation {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str(match self {
            Self::Status => STATUS_NAME,
            Self::Start => START_NAME,
            Self::Stop => STOP_NAME,
            Self::Enable => ENABLE_NAME,
            Self::Disable => DISABLE_NAME,
            Self::SetAutostart => SET_AUTOSTART_NAME,
        })
    }
}
