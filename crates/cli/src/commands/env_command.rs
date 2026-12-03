use crate::{
    commands::{
        command::start_report, env_arguments::EnvArguments, env_output::EnvOutput,
        env_shell::EnvShell,
    },
    error::{Error as CliError, Result as CliResult},
};

use sshepherd_core::AgentBackend;
use sshepherd_platform::is_native_pipe;

use std::{env, ffi::OsStr, path::Path};

/// The variable `ssh` and `ssh-add` read to find the agent.
const AUTH_SOCK_VARIABLE: &str = "SSH_AUTH_SOCK";

/// The variable Git Bash sets, to a name such as `MINGW64`, in every shell it
/// starts.
const MSYSTEM_VARIABLE: &str = "MSYSTEM";

/// The native agent's pipe, which `env` points `SSH_AUTH_SOCK` at. Windows'
/// `ssh` reads the variable as it is, so the usual backslash form is used.
const NATIVE_PIPE: &str = r"\\.\pipe\openssh-ssh-agent";

/// What `env` says when `ssh` already finds the agent.
const NOTHING_TO_SET_MESSAGE: &str =
    "nothing to set: ssh finds the SSH agent without SSH_AUTH_SOCK";

/// What `env` says in Git Bash, whose own `ssh` speaks only Unix sockets.
const GIT_BASH_NOTE: &str = "note: Git Bash's own ssh can't use the Windows SSH agent";

/// Prints the shell code that points `ssh` at the agent, after starting the
/// agent when `--start` asks.
///
/// Nothing is printed until every check has passed and the agent has
/// started, so on an error nothing reaches standard output.
pub(crate) fn env<B>(backend: &B, arguments: &EnvArguments) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let msystem = env::var_os(MSYSTEM_VARIABLE);
    let auth_sock = env::var_os(AUTH_SOCK_VARIABLE);
    env_report(backend, arguments, msystem.as_deref(), auth_sock.as_deref())?.print();
    Ok(())
}

/// What `env` prints, given `MSYSTEM`'s value `msystem` and
/// `SSH_AUTH_SOCK`'s value `auth_sock`, starting the agent first when
/// `--start` asks. What `start` says comes first among the messages.
///
/// The shell is worked out first and the agent started next, so an unknown
/// shell starts nothing.
///
/// # Errors
///
/// Returns [`CliError::UnknownShell`] for a `--shell` it doesn't know, and
/// `start`'s errors when `--start` can't start the agent.
pub(crate) fn env_report<B>(
    backend: &B,
    arguments: &EnvArguments,
    msystem: Option<&OsStr>,
    auth_sock: Option<&OsStr>,
) -> CliResult<EnvOutput>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let in_git_bash = msystem.is_some_and(|value| !value.is_empty());
    let shell = match arguments.shell.as_deref() {
        Some(name) => EnvShell::parse(name)?,
        None => EnvShell::current(msystem),
    };
    let mut started = Vec::new();
    if arguments.start {
        let (line, note) = start_report(backend)?;
        started.push(line);
        started.extend(note.map(str::to_owned));
    }
    let mut output = env_output(shell, auth_sock, in_git_bash);
    output.messages.splice(0..0, started);
    Ok(output)
}

/// What `env` prints for `shell`, given `SSH_AUTH_SOCK`'s value `auth_sock`
/// and whether the shell is Git Bash.
///
/// - In Git Bash, no code: anything exported there changes what Git's own
///   `ssh` uses, and that `ssh` can't use the pipe. It says there is nothing
///   to set unless `SSH_AUTH_SOCK` names another agent, then always notes
///   that Git's `ssh` can't use the Windows agent.
/// - Elsewhere, when `SSH_AUTH_SOCK` is unset, empty or the native pipe, it
///   says there is nothing to set.
/// - Otherwise, one line of code that points `SSH_AUTH_SOCK` at the pipe.
pub(crate) fn env_output(
    shell: EnvShell,
    auth_sock: Option<&OsStr>,
    in_git_bash: bool,
) -> EnvOutput {
    let elsewhere = auth_sock
        .filter(|value| !value.is_empty())
        .is_some_and(|value| !is_native_pipe(Path::new(value)));
    if in_git_bash {
        let mut messages = Vec::new();
        if !elsewhere {
            messages.push(NOTHING_TO_SET_MESSAGE.to_owned());
        }
        messages.push(GIT_BASH_NOTE.to_owned());
        EnvOutput {
            code: Vec::new(),
            messages,
        }
    } else if elsewhere {
        EnvOutput {
            code: vec![shell.set_line(NATIVE_PIPE)],
            messages: Vec::new(),
        }
    } else {
        EnvOutput {
            code: Vec::new(),
            messages: vec![NOTHING_TO_SET_MESSAGE.to_owned()],
        }
    }
}
