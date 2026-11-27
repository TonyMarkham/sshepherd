#[cfg(windows)]
use crate::openssh::{ssh_keygen::PROGRAM_NAME, system_program::OPENSSH_FOLDERS};
use crate::{
    Result as PlatformResult, SshKeygen,
    openssh::ssh_keygen::{COMMENT_OPTION, FILE_OPTION, TYPE_OPTION},
};

use sshepherd_core::KeyType;

#[cfg(windows)]
use std::{env::consts::EXE_SUFFIX, path::PathBuf};
use std::{ffi::OsStr, path::Path};

/// Where the new private key would go.
const KEY_PATH: &str = "keys/id_test";

/// A comment to store with the key.
const COMMENT: &str = "work laptop";

/// The arguments of the `ssh-keygen` command line for an RSA key at
/// [`KEY_PATH`], as text for comparing.
fn arguments(keygen: &SshKeygen, comment: Option<&str>) -> Vec<String> {
    keygen
        .command(KeyType::Rsa, Path::new(KEY_PATH), comment)
        .get_args()
        .map(OsStr::to_string_lossy)
        .map(String::from)
        .collect()
}

#[test]
fn given_no_comment_when_command_built_then_type_and_file_only() -> PlatformResult<()> {
    // given
    let keygen = SshKeygen::system()?;

    // when
    let arguments = arguments(&keygen, None);

    // then
    assert_eq!(
        arguments,
        [
            TYPE_OPTION,
            KeyType::Rsa.ssh_keygen_name(),
            FILE_OPTION,
            KEY_PATH
        ]
    );
    Ok(())
}

#[test]
fn given_comment_with_space_when_command_built_then_comment_is_one_argument() -> PlatformResult<()>
{
    // given
    let keygen = SshKeygen::system()?;

    // when
    let arguments = arguments(&keygen, Some(COMMENT));

    // then
    assert_eq!(
        arguments,
        [
            TYPE_OPTION,
            KeyType::Rsa.ssh_keygen_name(),
            FILE_OPTION,
            KEY_PATH,
            COMMENT_OPTION,
            COMMENT
        ]
    );
    Ok(())
}

#[cfg(windows)]
#[test]
fn given_windows_when_located_then_openssh_copy_under_windows_folder() -> PlatformResult<()> {
    // given
    let keygen = SshKeygen::system()?;
    let mut expected_end: PathBuf = OPENSSH_FOLDERS.iter().collect();
    expected_end.push(format!("{PROGRAM_NAME}{EXE_SUFFIX}"));

    // when
    let command = keygen.command(KeyType::Ed25519, Path::new(KEY_PATH), None);

    // then
    let program = Path::new(command.get_program());
    assert!(program.ends_with(&expected_end));
    assert!(program.is_absolute());
    Ok(())
}
