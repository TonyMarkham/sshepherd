use crate::{
    commands::keys_command::{is_closed_without_reply, standard_keys},
    error::Error as CliError,
};

use sshepherd_core::Error as CoreError;

use error_location::ErrorLocation;
use std::{
    error::Error as StdError,
    fs,
    io::{self, ErrorKind},
    panic::Location,
};

/// Results of tests that use the file system as well as sshepherd.
type TestResult = Result<(), Box<dyn StdError>>;

/// The standard Ed25519 key's file name.
const ED25519_NAME: &str = "id_ed25519";

/// The standard RSA key's file name.
const RSA_NAME: &str = "id_rsa";

/// A key file that is not one of the standard ones.
const OTHER_NAME: &str = "github";

/// What a test writes into a stand-in private key file. Only its presence
/// matters.
const PRIVATE_KEY_CONTENTS: &str = "stand-in private key";

#[test]
fn given_unknown_home_when_standard_keys_then_folder_unknown() {
    // given
    let ssh_folder = None;

    // when
    let result = standard_keys(ssh_folder);

    // then
    assert!(matches!(result, Err(CliError::KeyFolderUnknown { .. })));
}

#[test]
fn given_no_standard_files_when_standard_keys_then_no_standard_keys() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    fs::write(folder.path().join(OTHER_NAME), PRIVATE_KEY_CONTENTS)?;

    // when
    let result = standard_keys(Some(folder.path()));

    // then
    assert!(matches!(result, Err(CliError::NoStandardKeys { .. })));
    Ok(())
}

#[test]
fn given_rsa_and_ed25519_when_standard_keys_then_ed25519_first() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    fs::write(folder.path().join(RSA_NAME), PRIVATE_KEY_CONTENTS)?;
    fs::write(folder.path().join(ED25519_NAME), PRIVATE_KEY_CONTENTS)?;
    fs::write(folder.path().join(OTHER_NAME), PRIVATE_KEY_CONTENTS)?;

    // when
    let keys = standard_keys(Some(folder.path()))?;

    // then
    assert_eq!(
        keys,
        vec![
            folder.path().join(ED25519_NAME),
            folder.path().join(RSA_NAME)
        ]
    );
    Ok(())
}

#[test]
fn given_connection_closed_before_reply_when_checked_then_closed_without_reply() {
    // given
    let error = CoreError::AgentReceive {
        location: ErrorLocation::from(Location::caller()),
        source: io::Error::from(ErrorKind::UnexpectedEof),
    };

    // when
    let closed = is_closed_without_reply(&error);

    // then
    assert!(closed);
}

#[test]
fn given_refusal_when_checked_then_not_closed_without_reply() {
    // given
    let error = CoreError::AgentRefused {
        location: ErrorLocation::from(Location::caller()),
    };

    // when
    let closed = is_closed_without_reply(&error);

    // then
    assert!(!closed);
}
