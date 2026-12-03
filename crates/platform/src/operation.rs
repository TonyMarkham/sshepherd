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

/// The name shown for [`Operation::FindSshAgent`].
const FIND_SSH_AGENT_NAME: &str = "finding where ssh looks";

/// The name shown for [`Operation::Setup`]. The CLI's needs-admin message
/// names it as the command, so it is the command's name.
const SETUP_NAME: &str = "setup";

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
    /// [`AgentBackend::ssh_finds_agent`](sshepherd_core::AgentBackend::ssh_finds_agent).
    FindSshAgent,
    /// [`AgentBackend::setup_changes`](sshepherd_core::AgentBackend::setup_changes)
    /// and [`AgentBackend::make_setup_change`](sshepherd_core::AgentBackend::make_setup_change).
    Setup,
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
            Self::FindSshAgent => FIND_SSH_AGENT_NAME,
            Self::Setup => SETUP_NAME,
        })
    }
}
