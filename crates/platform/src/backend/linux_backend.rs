use crate::{
    error::{Error as PlatformError, Result as PlatformResult},
    operation::Operation,
};

use sshepherd_core::{
    AgentBackend, AgentStatus, DetectedAgent, Endpoint, SetupChange, SetupChangeKind,
};

/// Manages OpenSSH's `ssh-agent` on Linux, either as a systemd user unit or
/// as a process sshepherd starts itself.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxBackend;

impl AgentBackend for LinuxBackend {
    type Error = PlatformError;

    fn detect(&self) -> Vec<DetectedAgent> {
        // Detection is not written yet, so no agents are reported.
        Vec::new()
    }

    fn status(&self) -> PlatformResult<AgentStatus> {
        Err(PlatformError::not_implemented(Operation::Status))
    }

    fn start(&self) -> PlatformResult<Endpoint> {
        Err(PlatformError::not_implemented(Operation::Start))
    }

    fn stop(&self) -> PlatformResult<()> {
        Err(PlatformError::not_implemented(Operation::Stop))
    }

    fn enable(&self) -> PlatformResult<()> {
        Err(PlatformError::not_implemented(Operation::Enable))
    }

    fn disable(&self) -> PlatformResult<()> {
        Err(PlatformError::not_implemented(Operation::Disable))
    }

    fn set_autostart(&self, _enabled: bool) -> PlatformResult<()> {
        Err(PlatformError::not_implemented(Operation::SetAutostart))
    }

    fn ssh_finds_agent(&self) -> PlatformResult<bool> {
        Err(PlatformError::not_implemented(Operation::FindSshAgent))
    }

    fn setup_changes(&self, _account: Option<&str>) -> PlatformResult<Vec<SetupChange>> {
        Err(PlatformError::not_implemented(Operation::Setup))
    }

    fn make_setup_change(&self, _change: &SetupChangeKind) -> PlatformResult<()> {
        Err(PlatformError::not_implemented(Operation::Setup))
    }
}
