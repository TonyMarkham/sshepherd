use crate::{AgentState, AgentStatus, Endpoint, StartupType};

use std::path::PathBuf;

#[test]
fn given_missing_agent_when_shown_then_not_installed() {
    // given
    let status = AgentStatus::NotInstalled;

    // when
    let shown = status.to_string();

    // then
    assert_eq!(shown, "not installed");
}

#[test]
fn given_stopped_disabled_agent_when_shown_then_both_are_named() {
    // given
    let status = AgentStatus::Installed {
        state: AgentState::Stopped,
        startup: StartupType::Disabled,
    };

    // when
    let shown = status.to_string();

    // then
    assert_eq!(shown, "stopped (disabled)");
}

#[test]
fn given_running_automatic_agent_when_shown_then_endpoint_follows() {
    // given
    let pipe = PathBuf::from(r"\\.\pipe\openssh-ssh-agent");
    let status = AgentStatus::Installed {
        state: AgentState::Running(Endpoint::NamedPipe(pipe)),
        startup: StartupType::Automatic,
    };

    // when
    let shown = status.to_string();

    // then
    assert_eq!(shown, r"running (automatic) at \\.\pipe\openssh-ssh-agent");
}
