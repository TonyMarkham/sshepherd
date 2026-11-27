use crate::{
    Error as CoreError, KeyFingerprint,
    tests::test_key::{TEST_KEY_FINGERPRINT, TestResult},
};

/// The test key's fingerprint without its `SHA256:` prefix.
const WITHOUT_PREFIX: &str = "KJMAnxj6NLTzaeLR8n0qbwRaJmZpf7xlJBC+LVVsPdA";

/// A fingerprint whose base64 decodes to fewer bytes than a SHA-256 hash.
const TOO_SHORT: &str = "SHA256:KJMAnxj6";

/// A fingerprint with a character base64 never uses.
const NOT_BASE64: &str = "SHA256:KJMA*xj6NLTzaeLR8n0qbwRaJmZpf7xlJBC+LVVsPdA";

#[test]
fn given_fingerprint_as_listed_when_parsed_then_round_trips() -> TestResult {
    // given
    let text = TEST_KEY_FINGERPRINT;

    // when
    let fingerprint: KeyFingerprint = text.parse()?;

    // then
    assert_eq!(fingerprint.as_str(), TEST_KEY_FINGERPRINT);
    Ok(())
}

#[test]
fn given_text_without_prefix_when_parsed_then_malformed() {
    // given
    let text = WITHOUT_PREFIX;

    // when
    let result = text.parse::<KeyFingerprint>();

    // then
    assert!(matches!(
        result,
        Err(CoreError::FingerprintMalformed { .. })
    ));
}

#[test]
fn given_hash_too_short_when_parsed_then_malformed() {
    // given
    let text = TOO_SHORT;

    // when
    let result = text.parse::<KeyFingerprint>();

    // then
    assert!(matches!(
        result,
        Err(CoreError::FingerprintMalformed { .. })
    ));
}

#[test]
fn given_hash_that_is_not_base64_when_parsed_then_malformed() {
    // given
    let text = NOT_BASE64;

    // when
    let result = text.parse::<KeyFingerprint>();

    // then
    assert!(matches!(
        result,
        Err(CoreError::FingerprintMalformed { .. })
    ));
}
