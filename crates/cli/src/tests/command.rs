use crate::commands::command::next_step;

use sshepherd_core::{AgentState, AgentStatus, Endpoint, StartupType};

use std::path::PathBuf;

/// The pipe a running agent reports in these tests.
const PIPE: &str = r"\\.\pipe\openssh-ssh-agent";

/// The step `status` gives for a disabled agent. It must match
/// `ENABLE_STEP` in `crates/cli/src/commands/command.rs`.
const ENABLE_STEP: &str = "run `sshepherd enable --elevate`";

/// The step `status` gives for a stopped agent. It must match `START_STEP`
/// in `crates/cli/src/commands/command.rs`.
const START_STEP: &str = "run `sshepherd start`";

#[test]
fn given_running_agent_when_next_step_then_none() {
    // given
    let status = AgentStatus::Installed {
        state: AgentState::Running(Endpoint::NamedPipe(PathBuf::from(PIPE))),
        startup: StartupType::Automatic,
    };

    // when
    let step = next_step(&status);

    // then
    assert_eq!(step, None);
}

#[test]
fn given_disabled_agent_when_next_step_then_enable() {
    // given
    let status = AgentStatus::Installed {
        state: AgentState::Stopped,
        startup: StartupType::Disabled,
    };

    // when
    let step = next_step(&status);

    // then
    assert_eq!(step, Some(ENABLE_STEP));
}

#[test]
fn given_stopped_agent_when_next_step_then_start() {
    // given
    let status = AgentStatus::Installed {
        state: AgentState::Stopped,
        startup: StartupType::Manual,
    };

    // when
    let step = next_step(&status);

    // then
    assert_eq!(step, Some(START_STEP));
}

#[cfg(windows)]
#[test]
fn given_missing_agent_on_windows_when_next_step_then_install_hint() {
    // given
    let status = AgentStatus::NotInstalled;

    // when
    let step = next_step(&status);

    // then
    assert_eq!(step, Some(sshepherd_platform::INSTALL_HINT));
}

/// The name `status` gives the Windows agent service. It must match
/// `NATIVE_NAME` in `crates/cli/src/commands/command.rs`.
#[cfg(windows)]
const NATIVE_NAME: &str = "the Windows ssh-agent service";

/// A program no agent kind names.
#[cfg(windows)]
const UNKNOWN_PROGRAM: &str = "KeeAgent.exe";

#[cfg(windows)]
#[test]
fn given_native_agent_when_named_then_windows_service() {
    // given
    let agent = sshepherd_core::DetectedAgent::new(
        sshepherd_core::AgentKind::Native,
        Endpoint::NamedPipe(PathBuf::from(PIPE)),
        true,
    );

    // when
    let name = crate::commands::command::agent_name(&agent);

    // then
    assert_eq!(name, NATIVE_NAME);
}

#[cfg(windows)]
#[test]
fn given_unknown_program_when_named_then_its_file_name() {
    // given
    let agent = sshepherd_core::DetectedAgent::new(
        sshepherd_core::AgentKind::Other,
        Endpoint::NamedPipe(PathBuf::from(PIPE)),
        true,
    )
    .with_program(Some(UNKNOWN_PROGRAM.to_owned()));

    // when
    let name = crate::commands::command::agent_name(&agent);

    // then
    assert_eq!(name, UNKNOWN_PROGRAM);
}
