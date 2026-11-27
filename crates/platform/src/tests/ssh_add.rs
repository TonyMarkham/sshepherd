use crate::{
    Result as PlatformResult, SshAdd,
    openssh::ssh_add::{AUTH_SOCK_VARIABLE, PROGRAM_NAME},
};

use sshepherd_core::Endpoint;

use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

/// The private key to add.
const KEY_PATH: &str = "keys/id_test";

/// The Windows agent's named pipe, as the Windows backend reports it.
const PIPE_PATH: &str = r"\\.\pipe\openssh-ssh-agent";

#[test]
fn given_key_when_command_built_then_key_is_the_only_argument() -> PlatformResult<()> {
    // given
    let ssh_add = SshAdd::system()?;
    let endpoint = Endpoint::NamedPipe(PathBuf::from(PIPE_PATH));

    // when
    let command = ssh_add.command(&endpoint, Path::new(KEY_PATH));

    // then
    let arguments: Vec<&OsStr> = command.get_args().collect();
    assert_eq!(arguments, [OsStr::new(KEY_PATH)]);
    Ok(())
}

#[test]
fn given_endpoint_when_command_built_then_auth_sock_names_it() -> PlatformResult<()> {
    // given
    let ssh_add = SshAdd::system()?;
    let endpoint = Endpoint::NamedPipe(PathBuf::from(PIPE_PATH));

    // when
    let command = ssh_add.command(&endpoint, Path::new(KEY_PATH));

    // then
    let auth_sock = command
        .get_envs()
        .find(|(name, _)| *name == OsStr::new(AUTH_SOCK_VARIABLE))
        .and_then(|(_, value)| value);
    assert_eq!(auth_sock, Some(OsStr::new(PIPE_PATH)));
    Ok(())
}

#[test]
fn given_any_platform_when_located_then_program_is_ssh_add() -> PlatformResult<()> {
    // given
    let ssh_add = SshAdd::system()?;
    let endpoint = Endpoint::NamedPipe(PathBuf::from(PIPE_PATH));

    // when
    let command = ssh_add.command(&endpoint, Path::new(KEY_PATH));

    // then
    let program = Path::new(command.get_program());
    assert_eq!(program.file_stem(), Some(OsStr::new(PROGRAM_NAME)));
    Ok(())
}
