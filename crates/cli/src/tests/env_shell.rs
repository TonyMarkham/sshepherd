use crate::{commands::env_shell::EnvShell, error::Error as CliError};

use std::{error::Error as StdError, ffi::OsStr};

/// What a test that can fail returns.
type TestResult = Result<(), Box<dyn StdError>>;

/// The native agent's pipe, which `env` points `SSH_AUTH_SOCK` at.
const NATIVE_PIPE: &str = r"\\.\pipe\openssh-ssh-agent";

/// A value holding a single quote, which every shell must escape.
const QUOTED_VALUE: &str = "it's";

/// What Git Bash sets `MSYSTEM` to on 64-bit Windows.
const GIT_BASH_MSYSTEM: &str = "MINGW64";

#[test]
fn given_each_shell_name_when_parsed_then_that_shell() -> TestResult {
    // given
    let names = ["bash", "zsh", "fish", "powershell"];

    // when
    let shells = names
        .iter()
        .map(|name| EnvShell::parse(name))
        .collect::<Result<Vec<_>, _>>()?;

    // then
    assert_eq!(
        shells,
        [
            EnvShell::Bash,
            EnvShell::Zsh,
            EnvShell::Fish,
            EnvShell::PowerShell
        ]
    );
    Ok(())
}

#[test]
fn given_msystem_set_or_not_when_current_then_bash_or_powershell() {
    // given
    let git_bash = Some(OsStr::new(GIT_BASH_MSYSTEM));
    let elsewhere = None;

    // when
    let in_git_bash = EnvShell::current(git_bash);
    let outside = EnvShell::current(elsewhere);

    // then
    assert_eq!(in_git_bash, EnvShell::Bash);
    assert_eq!(outside, EnvShell::PowerShell);
}

#[test]
fn given_empty_msystem_when_current_then_powershell() {
    // given
    let msystem = Some(OsStr::new(""));

    // when
    let shell = EnvShell::current(msystem);

    // then
    assert_eq!(shell, EnvShell::PowerShell);
}

#[test]
fn given_unknown_or_wrongly_cased_name_when_parsed_then_unknown_shell() {
    // given
    let names = ["Fish", "ksh"];

    // when
    let parsed = names.map(EnvShell::parse);

    // then
    for result in parsed {
        assert!(matches!(result, Err(CliError::UnknownShell { .. })));
    }
}

#[test]
fn given_native_pipe_when_set_line_written_then_each_shell_gets_its_own_line() {
    // given
    let shells = [
        EnvShell::PowerShell,
        EnvShell::Bash,
        EnvShell::Zsh,
        EnvShell::Fish,
    ];

    // when
    let lines = shells.map(|shell| shell.set_line(NATIVE_PIPE));

    // then
    assert_eq!(
        lines,
        [
            r"$env:SSH_AUTH_SOCK = '\\.\pipe\openssh-ssh-agent'",
            r"export SSH_AUTH_SOCK='\\.\pipe\openssh-ssh-agent'",
            r"export SSH_AUTH_SOCK='\\.\pipe\openssh-ssh-agent'",
            r"set -gx SSH_AUTH_SOCK '\\\\.\\pipe\\openssh-ssh-agent'",
        ]
    );
}

#[test]
fn given_value_with_single_quote_when_set_line_written_then_quote_is_escaped() {
    // given
    let shells = [EnvShell::PowerShell, EnvShell::Bash, EnvShell::Fish];

    // when
    let lines = shells.map(|shell| shell.set_line(QUOTED_VALUE));

    // then
    assert_eq!(
        lines,
        [
            "$env:SSH_AUTH_SOCK = 'it''s'",
            r"export SSH_AUTH_SOCK='it'\''s'",
            r"set -gx SSH_AUTH_SOCK 'it\'s'",
        ]
    );
}
