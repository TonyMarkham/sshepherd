use crate::{
    commands::{
        env_arguments::EnvArguments,
        env_command::{env_output, env_report},
        env_output::EnvOutput,
        env_shell::EnvShell,
    },
    error::Error as CliError,
    tests::fake_backend::FakeBackend,
};

use sshepherd_core::{AgentState, AgentStatus, Endpoint, StartupType};

use std::{ffi::OsStr, path::PathBuf};

/// The native agent's pipe, as Windows usually writes it.
const NATIVE_PIPE: &str = r"\\.\pipe\openssh-ssh-agent";

/// The native agent's pipe as `IdentityAgent` names it.
const NATIVE_PIPE_FORWARD: &str = "//./pipe/openssh-ssh-agent";

/// Another agent's pipe.
const OTHER_PIPE: &str = r"\\.\pipe\pageant.x";

/// A Git for Windows agent socket, as Git Bash's `ssh-agent` sets it.
const GIT_SOCKET: &str = "/tmp/ssh-abc123/agent.42";

/// What `env` says when `ssh` already finds the agent. It must match
/// `NOTHING_TO_SET_MESSAGE` in `crates/cli/src/commands/env_command.rs`.
const NOTHING_TO_SET_MESSAGE: &str =
    "nothing to set: ssh finds the SSH agent without SSH_AUTH_SOCK";

/// What `env` notes in Git Bash. It must match `GIT_BASH_NOTE` in
/// `crates/cli/src/commands/env_command.rs`.
const GIT_BASH_NOTE: &str = "note: Git Bash's own ssh can't use the Windows SSH agent";

/// The output that says there is nothing to set, and nothing else.
fn nothing_to_set() -> EnvOutput {
    EnvOutput {
        code: Vec::new(),
        messages: vec![NOTHING_TO_SET_MESSAGE.to_owned()],
    }
}

#[test]
fn given_auth_sock_unset_empty_or_native_when_decided_then_nothing_to_set() {
    // given
    let values = [None, Some(OsStr::new("")), Some(OsStr::new(NATIVE_PIPE))];

    // when
    let outputs = values.map(|value| env_output(EnvShell::PowerShell, value, false));

    // then
    for output in outputs {
        assert_eq!(output, nothing_to_set());
    }
}

#[test]
fn given_auth_sock_with_forward_slashes_when_decided_then_nothing_to_set() {
    // given
    let value = Some(OsStr::new(NATIVE_PIPE_FORWARD));

    // when
    let output = env_output(EnvShell::PowerShell, value, false);

    // then
    assert_eq!(output, nothing_to_set());
}

#[test]
fn given_auth_sock_naming_another_pipe_when_decided_then_set_line_only() {
    // given
    let value = Some(OsStr::new(OTHER_PIPE));

    // when
    let output = env_output(EnvShell::PowerShell, value, false);

    // then
    assert_eq!(
        output,
        EnvOutput {
            code: vec![r"$env:SSH_AUTH_SOCK = '\\.\pipe\openssh-ssh-agent'".to_owned()],
            messages: Vec::new(),
        }
    );
}

#[test]
fn given_git_bash_without_auth_sock_when_decided_then_nothing_to_set_and_note() {
    // given
    let value = None;

    // when
    let output = env_output(EnvShell::Bash, value, true);

    // then
    assert_eq!(
        output,
        EnvOutput {
            code: Vec::new(),
            messages: vec![NOTHING_TO_SET_MESSAGE.to_owned(), GIT_BASH_NOTE.to_owned()],
        }
    );
}

/// A shell `env` doesn't know.
const UNKNOWN_SHELL: &str = "ksh";

/// What `start` says when the agent was already running at [`NATIVE_PIPE`].
const ALREADY_RUNNING_LINE: &str =
    r"the SSH agent is already running at \\.\pipe\openssh-ssh-agent";

/// The PowerShell line that points `SSH_AUTH_SOCK` at the native pipe.
const POWERSHELL_SET_LINE: &str = r"$env:SSH_AUTH_SOCK = '\\.\pipe\openssh-ssh-agent'";

/// `env`'s arguments with `--start`, and `--shell` when `shell` is given.
fn starting(shell: Option<&str>) -> EnvArguments {
    EnvArguments {
        shell: shell.map(str::to_owned),
        start: true,
    }
}

#[test]
fn given_unknown_shell_and_start_when_env_runs_then_unknown_shell_before_any_start() {
    // given
    // The fake's status fails, so asking about the agent before checking the
    // shell would give that error instead.
    let backend = FakeBackend::default();

    // when
    let report = env_report(&backend, &starting(Some(UNKNOWN_SHELL)), None, None);

    // then
    assert!(matches!(report, Err(CliError::UnknownShell { .. })));
}

#[test]
fn given_agent_that_cannot_be_started_when_env_runs_with_start_then_error_and_no_code() {
    // given
    let backend = FakeBackend::default();

    // when
    let report = env_report(
        &backend,
        &starting(None),
        None,
        Some(OsStr::new(OTHER_PIPE)),
    );

    // then
    assert!(matches!(report, Err(CliError::AgentDisabled { .. })));
}

#[test]
fn given_running_agent_when_env_runs_with_start_then_start_line_on_standard_error_and_code_only_on_standard_output()
-> Result<(), CliError> {
    // given
    let backend = FakeBackend {
        status: Some(AgentStatus::Installed {
            state: AgentState::Running(Endpoint::NamedPipe(PathBuf::from(NATIVE_PIPE))),
            startup: StartupType::Automatic,
        }),
        ssh_finds_agent: Some(true),
        ..FakeBackend::default()
    };

    // when
    let report = env_report(
        &backend,
        &starting(None),
        None,
        Some(OsStr::new(OTHER_PIPE)),
    )?;

    // then
    assert_eq!(
        report,
        EnvOutput {
            code: vec![POWERSHELL_SET_LINE.to_owned()],
            messages: vec![ALREADY_RUNNING_LINE.to_owned()],
        }
    );
    Ok(())
}

#[test]
fn given_git_bash_with_another_agent_when_decided_then_note_only_and_no_code() {
    // given
    let value = Some(OsStr::new(GIT_SOCKET));

    // when
    let output = env_output(EnvShell::Bash, value, true);

    // then
    assert_eq!(
        output,
        EnvOutput {
            code: Vec::new(),
            messages: vec![GIT_BASH_NOTE.to_owned()],
        }
    );
}
