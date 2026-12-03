#[cfg(windows)]
use crate::commands::{
    command::sudo_env_line, env_arguments::EnvArguments, invocation::Invocation,
};
use crate::{
    commands::{
        command::{Command, next_step, ssh_note, start_report},
        setup_arguments::SetupArguments,
    },
    error::Error as CliError,
    tests::fake_backend::FakeBackend,
};

use sshepherd_core::{AgentState, AgentStatus, Endpoint, StartupType};
#[cfg(windows)]
use sshepherd_core::{SetupChange, SetupChangeKind};

use std::path::PathBuf;
#[cfg(windows)]
use std::process::ExitCode;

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

/// The note `start` adds when `ssh` won't find the agent.
const SSH_MISSES_AGENT_NOTE: &str = "note: ssh won't find this agent yet; run `sshepherd config`";

#[test]
fn given_ssh_misses_agent_when_noted_then_config_note() {
    // given
    let backend = FakeBackend {
        ssh_finds_agent: Some(false),
        ..FakeBackend::default()
    };

    // when
    let note = ssh_note(&backend);

    // then
    assert_eq!(note, Some(SSH_MISSES_AGENT_NOTE));
}

#[test]
fn given_ssh_finds_agent_when_noted_then_no_note() {
    // given
    let backend = FakeBackend {
        ssh_finds_agent: Some(true),
        ..FakeBackend::default()
    };

    // when
    let note = ssh_note(&backend);

    // then
    assert_eq!(note, None);
}

#[test]
fn given_where_ssh_looks_unknown_when_noted_then_no_note() {
    // given
    let backend = FakeBackend::default();

    // when
    let note = ssh_note(&backend);

    // then
    assert_eq!(note, None);
}

/// What `start` says when the agent was already running at [`PIPE`].
const ALREADY_RUNNING_LINE: &str =
    r"the SSH agent is already running at \\.\pipe\openssh-ssh-agent";

#[test]
fn given_running_agent_that_ssh_misses_when_started_then_already_running_line_and_config_note()
-> Result<(), CliError> {
    // given
    // The fake refuses to start anything, so the result can only come from
    // the agent that is already running.
    let backend = FakeBackend {
        status: Some(AgentStatus::Installed {
            state: AgentState::Running(Endpoint::NamedPipe(PathBuf::from(PIPE))),
            startup: StartupType::Automatic,
        }),
        ssh_finds_agent: Some(false),
        ..FakeBackend::default()
    };

    // when
    let report = start_report(&backend)?;

    // then
    assert_eq!(
        report,
        (ALREADY_RUNNING_LINE.to_owned(), Some(SSH_MISSES_AGENT_NOTE))
    );
    Ok(())
}

/// What `sudo-env` says on Windows. It must match
/// `SUDO_ENV_NOT_NEEDED_MESSAGE` in `crates/cli/src/commands/command.rs`.
#[cfg(windows)]
const SUDO_ENV_NOT_NEEDED_LINE: &str =
    "sudo-env isn't needed here: an elevated process uses the same SSH agent";

/// A shell `env` doesn't know.
#[cfg(windows)]
const UNKNOWN_SHELL: &str = "ksh";

/// How sshepherd was started.
#[cfg(windows)]
const fn invocation(elevate: bool, relaunched: bool) -> Invocation {
    Invocation {
        elevate,
        relaunched,
    }
}

#[cfg(windows)]
#[test]
fn given_any_flags_on_windows_when_sudo_env_line_then_not_needed() -> Result<(), CliError> {
    // given
    let flags = [(false, false), (true, false), (false, true), (true, true)];

    // when
    let lines = flags
        .into_iter()
        .map(|(install, dry_run)| sudo_env_line(install, dry_run))
        .collect::<Result<Vec<_>, _>>()?;

    // then
    assert_eq!(lines, [SUDO_ENV_NOT_NEEDED_LINE; 4]);
    Ok(())
}

#[cfg(windows)]
#[test]
fn given_sudo_env_on_windows_when_run_then_exit_success_without_the_agent() -> Result<(), CliError>
{
    // given
    // The fake fails every question about the agent, so success means
    // `sudo-env` asked none.
    let backend = FakeBackend::default();
    let command = Command::SudoEnv {
        install: true,
        dry_run: false,
    };

    // when
    let code = command.run(&backend, &invocation(false, false))?;

    // then
    assert_eq!(code, ExitCode::SUCCESS);
    Ok(())
}

#[cfg(windows)]
#[test]
fn given_setup_with_every_change_in_place_when_run_then_exit_success_and_nothing_made()
-> Result<(), CliError> {
    // given
    // The fake fails `status`, so success means the command reached `setup`,
    // the one that reads the changes.
    let backend = FakeBackend {
        setup_changes: Some(vec![
            SetupChange::new(SetupChangeKind::EnableAgent, true),
            SetupChange::new(SetupChangeKind::StartAtBoot, true),
        ]),
        ..FakeBackend::default()
    };
    let command = Command::Setup(SetupArguments {
        dry_run: false,
        account: None,
    });

    // when
    let code = command.run(&backend, &invocation(true, false))?;

    // then
    assert_eq!(code, ExitCode::SUCCESS);
    assert!(backend.attempted.borrow().is_empty());
    Ok(())
}

#[cfg(windows)]
#[test]
fn given_env_with_unknown_shell_when_run_then_unknown_shell() {
    // given
    let command = Command::Env(EnvArguments {
        shell: Some(UNKNOWN_SHELL.to_owned()),
        start: true,
    });

    // when
    let result = command.run(&FakeBackend::default(), &invocation(false, false));

    // then
    assert!(matches!(result, Err(CliError::UnknownShell { .. })));
}

#[test]
fn given_setup_when_asked_whether_it_relaunches_itself_then_yes() {
    // given
    let command = Command::Setup(SetupArguments {
        dry_run: false,
        account: None,
    });

    // when
    let relaunches = command.relaunches_itself();

    // then
    assert!(relaunches);
}

#[test]
fn given_other_commands_when_asked_whether_they_relaunch_themselves_then_no() {
    // given
    let commands = [
        Command::Status,
        Command::Start,
        Command::Stop,
        Command::Config { dry_run: false },
    ];

    // when
    let relaunches = commands.each_ref().map(Command::relaunches_itself);

    // then
    assert_eq!(relaunches, [false; 4]);
}
