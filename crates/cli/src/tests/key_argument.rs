use crate::{commands::key_argument::KeyArgument, error::Error as CliError};

use std::{error::Error as StdError, fs, path::PathBuf};

/// Results of tests that use the file system as well as sshepherd.
type TestResult = Result<(), Box<dyn StdError>>;

/// A fingerprint as `keys list` prints it.
const FINGERPRINT: &str = "SHA256:KJMAnxj6NLTzaeLR8n0qbwRaJmZpf7xlJBC+LVVsPdA";

/// The `.pub` line of a throwaway Ed25519 key whose fingerprint is
/// [`FINGERPRINT`]. The private half was deleted as soon as it was made.
const PUBLIC_KEY_LINE: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMBVm83fa0N0VZ28tBmm1fTKpy0Biq8U/3Hcxl9nfFRu test@sshepherd";

/// A fingerprint no key file in the tests has.
const OTHER_FINGERPRINT: &str = "SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

/// The private key's file name inside a test's temporary folder.
const PRIVATE_KEY_NAME: &str = "id_test";

/// The public key's file name beside [`PRIVATE_KEY_NAME`].
const PUBLIC_KEY_NAME: &str = "id_test.pub";

/// What a test writes into a stand-in private key file. Only its presence
/// matters.
const PRIVATE_KEY_CONTENTS: &str = "stand-in private key";

/// A key file path.
const KEY_PATH: &str = "C:/Users/me/.ssh/id_ed25519";

#[test]
fn given_fingerprint_text_when_parsed_then_fingerprint() {
    // given
    let text = FINGERPRINT;

    // when
    let Ok(argument) = text.parse::<KeyArgument>();

    // then
    assert!(matches!(
        argument,
        KeyArgument::Fingerprint(fingerprint) if fingerprint.as_str() == FINGERPRINT
    ));
}

#[test]
fn given_path_text_when_parsed_then_file() {
    // given
    let text = KEY_PATH;

    // when
    let Ok(argument) = text.parse::<KeyArgument>();

    // then
    assert_eq!(argument, KeyArgument::File(PathBuf::from(KEY_PATH)));
}

#[test]
fn given_private_key_file_when_located_then_that_file() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    let private_key = folder.path().join(PRIVATE_KEY_NAME);
    fs::write(&private_key, PRIVATE_KEY_CONTENTS)?;
    let argument = KeyArgument::File(private_key.clone());

    // when
    let located = argument.private_key(None)?;

    // then
    assert_eq!(located, private_key);
    Ok(())
}

#[test]
fn given_pub_file_when_located_then_private_key_beside_it() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    let private_key = folder.path().join(PRIVATE_KEY_NAME);
    fs::write(&private_key, PRIVATE_KEY_CONTENTS)?;
    let argument = KeyArgument::File(folder.path().join(PUBLIC_KEY_NAME));

    // when
    let located = argument.private_key(None)?;

    // then
    assert_eq!(located, private_key);
    Ok(())
}

#[test]
fn given_pub_file_without_private_key_when_located_then_missing() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    let public_key = folder.path().join(PUBLIC_KEY_NAME);
    fs::write(&public_key, PUBLIC_KEY_LINE)?;
    let argument = KeyArgument::File(public_key);

    // when
    let result = argument.private_key(None);

    // then
    assert!(matches!(result, Err(CliError::PrivateKeyMissing { .. })));
    Ok(())
}

#[test]
fn given_fingerprint_of_key_in_folder_when_located_then_its_private_key() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    let private_key = folder.path().join(PRIVATE_KEY_NAME);
    fs::write(&private_key, PRIVATE_KEY_CONTENTS)?;
    fs::write(folder.path().join(PUBLIC_KEY_NAME), PUBLIC_KEY_LINE)?;
    let Ok(argument) = FINGERPRINT.parse::<KeyArgument>();

    // when
    let located = argument.private_key(Some(folder.path()))?;

    // then
    assert_eq!(located, private_key);
    Ok(())
}

#[test]
fn given_fingerprint_no_file_has_when_located_then_not_on_disk() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    fs::write(folder.path().join(PUBLIC_KEY_NAME), PUBLIC_KEY_LINE)?;
    let Ok(argument) = OTHER_FINGERPRINT.parse::<KeyArgument>();

    // when
    let result = argument.private_key(Some(folder.path()));

    // then
    assert!(matches!(result, Err(CliError::FingerprintNotOnDisk { .. })));
    Ok(())
}

#[test]
fn given_fingerprint_and_no_home_when_located_then_folder_unknown() {
    // given
    let Ok(argument) = FINGERPRINT.parse::<KeyArgument>();

    // when
    let result = argument.private_key(None);

    // then
    assert!(matches!(result, Err(CliError::KeyFolderUnknown { .. })));
}
