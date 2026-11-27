use crate::{
    Error as CoreError, PublicKeyFile,
    tests::test_key::{
        TEST_KEY_ALGORITHM, TEST_KEY_BASE64, TEST_KEY_COMMENT, TEST_KEY_FINGERPRINT, TestResult,
        test_key_line,
    },
};

use std::path::Path;

/// A `.pub` path with no private key beside it on disk.
const NOWHERE: &str = "no-such-folder/id_test.pub";

/// A comment with spaces in it, which must survive as one field.
const SPACED_COMMENT: &str = "work laptop key";

/// Key data with a character base64 never uses.
const NOT_BASE64: &str = "not*base64";

/// A file holding only blank lines.
const BLANK_LINES: &str = "\n\n";

/// A private key path, with a dot in its folder name to show only the file
/// name's extension counts.
const PRIVATE_KEY_PATH: &str = "keys.d/id_ed25519";

/// The public key path that belongs to [`PRIVATE_KEY_PATH`].
const PUBLIC_KEY_PATH: &str = "keys.d/id_ed25519.pub";

#[test]
fn given_line_with_comment_when_parsed_then_every_field_is_read() -> TestResult {
    // given
    let text = test_key_line();

    // when
    let file = PublicKeyFile::parse(Path::new(NOWHERE), &text)?;

    // then
    assert_eq!(file.algorithm, TEST_KEY_ALGORITHM);
    assert_eq!(file.fingerprint.as_str(), TEST_KEY_FINGERPRINT);
    assert_eq!(file.comment, TEST_KEY_COMMENT);
    assert_eq!(file.private_key, None);
    Ok(())
}

#[test]
fn given_comment_with_spaces_when_parsed_then_kept_whole() -> TestResult {
    // given
    let text = format!("{TEST_KEY_ALGORITHM} {TEST_KEY_BASE64} {SPACED_COMMENT}\n");

    // when
    let file = PublicKeyFile::parse(Path::new(NOWHERE), &text)?;

    // then
    assert_eq!(file.comment, SPACED_COMMENT);
    Ok(())
}

#[test]
fn given_line_without_comment_when_parsed_then_comment_is_empty() -> TestResult {
    // given
    let text = format!("{TEST_KEY_ALGORITHM} {TEST_KEY_BASE64}");

    // when
    let file = PublicKeyFile::parse(Path::new(NOWHERE), &text)?;

    // then
    assert!(file.comment.is_empty());
    Ok(())
}

#[test]
fn given_key_data_that_is_not_base64_when_parsed_then_malformed() {
    // given
    let text = format!("{TEST_KEY_ALGORITHM} {NOT_BASE64} {TEST_KEY_COMMENT}");

    // when
    let result = PublicKeyFile::parse(Path::new(NOWHERE), &text);

    // then
    assert!(matches!(result, Err(CoreError::KeyFileMalformed { .. })));
}

#[test]
fn given_line_with_one_field_when_parsed_then_malformed() {
    // given
    let text = TEST_KEY_ALGORITHM;

    // when
    let result = PublicKeyFile::parse(Path::new(NOWHERE), text);

    // then
    assert!(matches!(result, Err(CoreError::KeyFileMalformed { .. })));
}

#[test]
fn given_empty_file_when_parsed_then_malformed() {
    // given
    let text = BLANK_LINES;

    // when
    let result = PublicKeyFile::parse(Path::new(NOWHERE), text);

    // then
    assert!(matches!(result, Err(CoreError::KeyFileMalformed { .. })));
}

#[test]
fn given_private_key_path_when_located_then_pub_is_added() {
    // given
    let private_key = Path::new(PRIVATE_KEY_PATH);

    // when
    let public = PublicKeyFile::path_for(private_key);

    // then
    assert_eq!(public, Path::new(PUBLIC_KEY_PATH));
}

#[test]
fn given_pub_path_when_located_then_unchanged() {
    // given
    let public = Path::new(PUBLIC_KEY_PATH);

    // when
    let located = PublicKeyFile::path_for(public);

    // then
    assert_eq!(located, public);
}

#[test]
fn given_pub_path_when_private_key_located_then_pub_is_dropped() {
    // given
    let public = Path::new(PUBLIC_KEY_PATH);

    // when
    let private_key = PublicKeyFile::private_key_path_for(public);

    // then
    assert_eq!(private_key, Path::new(PRIVATE_KEY_PATH));
}

#[test]
fn given_private_key_path_when_private_key_located_then_unchanged() {
    // given
    let private_key = Path::new(PRIVATE_KEY_PATH);

    // when
    let located = PublicKeyFile::private_key_path_for(private_key);

    // then
    assert_eq!(located, private_key);
}
