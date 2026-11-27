use crate::{
    Error as CoreError, KeyFileScan,
    tests::test_key::{TEST_KEY_FINGERPRINT, TestResult, test_key_line},
};

use std::fs;
use tempfile::TempDir;

/// The name of the test key's private key file in a scanned folder.
const PRIVATE_KEY_NAME: &str = "id_ed25519";

/// The name of the test key's public key file in a scanned folder.
const PUBLIC_KEY_NAME: &str = "id_ed25519.pub";

/// Files OpenSSH keeps in `.ssh` that are not keys, which a scan must pass
/// over.
const OTHER_FILE_NAMES: [&str; 2] = ["known_hosts", "config"];

/// What the stand-in files hold. A scan reads only the `.pub` files.
const EMPTY_CONTENTS: &str = "";

/// What a `.pub` file holds when it is not a public key.
const NOT_A_KEY: &str = "not a key";

/// The name of a folder that is never created.
const MISSING_FOLDER_NAME: &str = "missing";

/// The failure reported when a scan that should find a key finds none.
const NO_KEY_FOUND: &str = "no key file found";

#[test]
fn given_key_pair_among_other_files_when_scanned_then_only_the_key_is_found() -> TestResult {
    // given
    let folder = TempDir::new()?;
    fs::write(folder.path().join(PUBLIC_KEY_NAME), test_key_line())?;
    fs::write(folder.path().join(PRIVATE_KEY_NAME), EMPTY_CONTENTS)?;
    for name in OTHER_FILE_NAMES {
        fs::write(folder.path().join(name), EMPTY_CONTENTS)?;
    }

    // when
    let scan = KeyFileScan::of(folder.path())?;

    // then
    assert_eq!(scan.files.len(), 1);
    assert!(scan.problems.is_empty());
    let file = scan.files.first().ok_or(NO_KEY_FOUND)?;
    assert_eq!(file.fingerprint.as_str(), TEST_KEY_FINGERPRINT);
    assert_eq!(
        file.private_key.as_deref(),
        Some(folder.path().join(PRIVATE_KEY_NAME).as_path())
    );
    Ok(())
}

#[test]
fn given_pub_file_that_is_not_a_key_when_scanned_then_reported_as_a_problem() -> TestResult {
    // given
    let folder = TempDir::new()?;
    fs::write(folder.path().join(PUBLIC_KEY_NAME), NOT_A_KEY)?;

    // when
    let scan = KeyFileScan::of(folder.path())?;

    // then
    assert!(scan.files.is_empty());
    assert!(matches!(
        scan.problems.as_slice(),
        [CoreError::KeyFileMalformed { .. }]
    ));
    Ok(())
}

#[test]
fn given_missing_folder_when_scanned_then_empty() -> TestResult {
    // given
    let folder = TempDir::new()?;
    let missing = folder.path().join(MISSING_FOLDER_NAME);

    // when
    let scan = KeyFileScan::of(&missing)?;

    // then
    assert!(scan.files.is_empty());
    assert!(scan.problems.is_empty());
    Ok(())
}
