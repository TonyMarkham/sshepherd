use crate::{commands::new_key_path::NewKeyPath, error::Error as CliError};

use sshepherd_core::KeyType;

use std::{
    error::Error as StdError,
    fs,
    path::{Path, PathBuf},
};

/// Results of tests that use the file system as well as sshepherd.
type TestResult = Result<(), Box<dyn StdError>>;

/// A `.ssh` folder that is never touched on disk.
const SSH_FOLDER: &str = "home/me/.ssh";

/// A plain key name, with no folder in it.
const PLAIN_NAME: &str = "github";

/// A key path with a folder in it.
const FULL_PATH: &str = "keys/work/id_work";

/// A key name that ends in `.pub`.
const PUBLIC_NAME: &str = "github.pub";

/// The `.ssh` folder a test makes inside its temporary folder.
const NEW_SSH_FOLDER: &str = ".ssh";

/// What a test writes into a key file that is already there.
const EXISTING_CONTENTS: &str = "already here";

#[test]
fn given_no_name_when_resolved_then_usual_name_in_ssh_folder() -> Result<(), CliError> {
    // given
    let folder = Path::new(SSH_FOLDER);

    // when
    let path = NewKeyPath::resolve(None, KeyType::Rsa, Some(folder))?;

    // then
    assert_eq!(
        path.private_key(),
        folder.join(KeyType::Rsa.default_file_name())
    );
    Ok(())
}

#[test]
fn given_plain_name_when_resolved_then_in_ssh_folder() -> Result<(), CliError> {
    // given
    let folder = Path::new(SSH_FOLDER);

    // when
    let path = NewKeyPath::resolve(Some(Path::new(PLAIN_NAME)), KeyType::Ed25519, Some(folder))?;

    // then
    assert_eq!(path.private_key(), folder.join(PLAIN_NAME));
    Ok(())
}

#[test]
fn given_full_path_when_resolved_then_used_as_given() -> Result<(), CliError> {
    // given
    let name = Path::new(FULL_PATH);

    // when
    let path = NewKeyPath::resolve(Some(name), KeyType::Ed25519, Some(Path::new(SSH_FOLDER)))?;

    // then
    assert_eq!(path.private_key(), name);
    Ok(())
}

#[test]
fn given_full_path_and_no_home_when_resolved_then_used_as_given() -> Result<(), CliError> {
    // given
    let name = Path::new(FULL_PATH);

    // when
    let path = NewKeyPath::resolve(Some(name), KeyType::Ed25519, None)?;

    // then
    assert_eq!(path.private_key(), name);
    Ok(())
}

#[test]
fn given_plain_name_and_no_home_when_resolved_then_folder_unknown() {
    // given
    let name = Path::new(PLAIN_NAME);

    // when
    let result = NewKeyPath::resolve(Some(name), KeyType::Ed25519, None);

    // then
    assert!(matches!(result, Err(CliError::KeyFolderUnknown { .. })));
}

#[test]
fn given_name_ending_in_pub_when_resolved_then_refused() {
    // given
    let name = Path::new(PUBLIC_NAME);

    // when
    let result = NewKeyPath::resolve(Some(name), KeyType::Ed25519, Some(Path::new(SSH_FOLDER)));

    // then
    assert!(matches!(result, Err(CliError::KeyNameIsPublic { .. })));
}

#[test]
fn given_neither_file_there_when_checked_then_free() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    let path = NewKeyPath::resolve(
        Some(Path::new(PLAIN_NAME)),
        KeyType::Ed25519,
        Some(folder.path()),
    )?;

    // when
    let result = path.ensure_free();

    // then
    assert!(result.is_ok());
    Ok(())
}

#[test]
fn given_private_key_there_when_checked_then_exists() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    let path = NewKeyPath::resolve(
        Some(Path::new(PLAIN_NAME)),
        KeyType::Ed25519,
        Some(folder.path()),
    )?;
    fs::write(path.private_key(), EXISTING_CONTENTS)?;

    // when
    let result = path.ensure_free();

    // then
    assert!(matches!(
        result,
        Err(CliError::KeyFileExists { path: existing, .. }) if existing == path.private_key()
    ));
    Ok(())
}

#[test]
fn given_only_public_key_there_when_checked_then_exists() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    let path = NewKeyPath::resolve(
        Some(Path::new(PLAIN_NAME)),
        KeyType::Ed25519,
        Some(folder.path()),
    )?;
    fs::write(path.public_key(), EXISTING_CONTENTS)?;

    // when
    let result = path.ensure_free();

    // then
    assert!(matches!(
        result,
        Err(CliError::KeyFileExists { path: existing, .. }) if existing == path.public_key()
    ));
    Ok(())
}

#[test]
fn given_missing_ssh_folder_when_created_then_it_exists() -> TestResult {
    // given
    let home = tempfile::tempdir()?;
    let ssh_folder: PathBuf = home.path().join(NEW_SSH_FOLDER);
    let path = NewKeyPath::resolve(None, KeyType::Ed25519, Some(&ssh_folder))?;

    // when
    path.create_folder()?;

    // then
    assert!(ssh_folder.is_dir());
    Ok(())
}
