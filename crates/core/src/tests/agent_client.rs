use crate::{
    AgentClient, Error as CoreError,
    protocol::agent_client::{
        MAX_REPLY_LENGTH, SSH_AGENT_FAILURE, SSH_AGENT_IDENTITIES_ANSWER, SSH_AGENT_SUCCESS,
        SSH_AGENTC_LOCK, SSH_AGENTC_REMOVE_ALL_IDENTITIES, SSH_AGENTC_REMOVE_IDENTITY,
        SSH_AGENTC_REQUEST_IDENTITIES, SSH_AGENTC_UNLOCK,
    },
    tests::{
        fake_stream::FakeStream,
        test_key::{
            TEST_KEY_ALGORITHM, TEST_KEY_BASE64, TEST_KEY_COMMENT, TEST_KEY_FINGERPRINT, TestResult,
        },
    },
};

use base64ct::{Base64, Encoding};
use std::error::Error as StdError;

/// A message type no agent reply uses.
const UNUSED_MESSAGE_TYPE: u8 = 99;

/// A passphrase to lock and unlock the fake agent with.
const PASSPHRASE: &[u8] = b"correct horse battery staple";

/// The size of a message's type field, which its length prefix counts along
/// with the contents.
const MESSAGE_TYPE_SIZE: usize = size_of::<u8>();

/// `bytes` as an SSH `string`: a big-endian `uint32` length, then the bytes.
fn wire_string(bytes: &[u8]) -> Result<Vec<u8>, Box<dyn StdError>> {
    let mut encoded = u32::try_from(bytes.len())?.to_be_bytes().to_vec();
    encoded.extend_from_slice(bytes);
    Ok(encoded)
}

/// A whole agent message: its length, its type, then `contents`.
fn message(message_type: u8, contents: &[u8]) -> Result<Vec<u8>, Box<dyn StdError>> {
    let length = u32::try_from(contents.len().saturating_add(MESSAGE_TYPE_SIZE))?;
    let mut encoded = length.to_be_bytes().to_vec();
    encoded.push(message_type);
    encoded.extend_from_slice(contents);
    Ok(encoded)
}

/// An identities answer that announces `count` keys and holds the test key
/// `held` times. A `count` above `held` makes a reply that ends early.
fn identities_answer(count: u32, held: usize) -> Result<Vec<u8>, Box<dyn StdError>> {
    let blob = Base64::decode_vec(TEST_KEY_BASE64)?;
    let mut contents = count.to_be_bytes().to_vec();
    for _ in 0..held {
        contents.extend(wire_string(&blob)?);
        contents.extend(wire_string(TEST_KEY_COMMENT.as_bytes())?);
    }
    message(SSH_AGENT_IDENTITIES_ANSWER, &contents)
}

#[test]
fn given_one_key_when_listed_then_fingerprint_matches_ssh_keygen() -> TestResult {
    // given
    let mut stream = FakeStream::replying(identities_answer(1, 1)?);

    // when
    let keys = AgentClient::new(&mut stream).list_keys()?;

    // then
    assert_eq!(keys.len(), 1);
    let key = keys.first().ok_or("no key listed")?;
    assert_eq!(key.fingerprint.as_str(), TEST_KEY_FINGERPRINT);
    assert_eq!(key.algorithm.as_deref(), Some(TEST_KEY_ALGORITHM));
    assert_eq!(key.comment, TEST_KEY_COMMENT);
    Ok(())
}

#[test]
fn given_one_key_when_shown_then_like_ssh_add() -> TestResult {
    // given
    let mut stream = FakeStream::replying(identities_answer(1, 1)?);
    let keys = AgentClient::new(&mut stream).list_keys()?;
    let key = keys.first().ok_or("no key listed")?;

    // when
    let shown = key.to_string();

    // then
    assert_eq!(
        shown,
        format!("{TEST_KEY_FINGERPRINT} {TEST_KEY_COMMENT} ({TEST_KEY_ALGORITHM})")
    );
    Ok(())
}

#[test]
fn given_no_keys_when_listed_then_empty() -> TestResult {
    // given
    let mut stream = FakeStream::replying(identities_answer(0, 0)?);

    // when
    let keys = AgentClient::new(&mut stream).list_keys()?;

    // then
    assert!(keys.is_empty());
    Ok(())
}

#[test]
fn given_any_agent_when_listed_then_request_identities_is_sent() -> TestResult {
    // given
    let mut stream = FakeStream::replying(identities_answer(0, 0)?);

    // when
    AgentClient::new(&mut stream).list_keys()?;

    // then
    assert_eq!(stream.sent, message(SSH_AGENTC_REQUEST_IDENTITIES, &[])?);
    Ok(())
}

#[test]
fn given_failure_reply_when_listed_then_refused() -> TestResult {
    // given
    let mut stream = FakeStream::replying(message(SSH_AGENT_FAILURE, &[])?);

    // when
    let result = AgentClient::new(&mut stream).list_keys();

    // then
    assert!(matches!(result, Err(CoreError::AgentRefused { .. })));
    Ok(())
}

#[test]
fn given_unexpected_reply_when_listed_then_reports_its_type() -> TestResult {
    // given
    let mut stream = FakeStream::replying(message(UNUSED_MESSAGE_TYPE, &[])?);

    // when
    let result = AgentClient::new(&mut stream).list_keys();

    // then
    assert!(matches!(
        result,
        Err(CoreError::ReplyUnexpected {
            message_type: UNUSED_MESSAGE_TYPE,
            ..
        })
    ));
    Ok(())
}

#[test]
fn given_count_above_keys_held_when_listed_then_truncated() -> TestResult {
    // given
    let mut stream = FakeStream::replying(identities_answer(2, 1)?);

    // when
    let result = AgentClient::new(&mut stream).list_keys();

    // then
    assert!(matches!(result, Err(CoreError::ReplyTruncated { .. })));
    Ok(())
}

#[test]
fn given_reply_over_the_limit_when_listed_then_too_long() -> TestResult {
    // given
    let length = u32::try_from(MAX_REPLY_LENGTH.saturating_add(1))?;
    let mut stream = FakeStream::replying(length.to_be_bytes().to_vec());

    // when
    let result = AgentClient::new(&mut stream).list_keys();

    // then
    assert!(matches!(result, Err(CoreError::ReplyTooLong { .. })));
    Ok(())
}

#[test]
fn given_agent_that_closes_without_replying_when_listed_then_receive_fails() {
    // given
    let mut stream = FakeStream::replying(Vec::new());

    // when
    let result = AgentClient::new(&mut stream).list_keys();

    // then
    assert!(matches!(result, Err(CoreError::AgentReceive { .. })));
}

#[test]
fn given_held_key_when_removed_then_remove_identity_names_it() -> TestResult {
    // given
    let blob = Base64::decode_vec(TEST_KEY_BASE64)?;
    let mut stream = FakeStream::replying(message(SSH_AGENT_SUCCESS, &[])?);

    // when
    AgentClient::new(&mut stream).remove_key(&blob)?;

    // then
    assert_eq!(
        stream.sent,
        message(SSH_AGENTC_REMOVE_IDENTITY, &wire_string(&blob)?)?
    );
    Ok(())
}

#[test]
fn given_key_the_agent_lacks_when_removed_then_refused() -> TestResult {
    // given
    let blob = Base64::decode_vec(TEST_KEY_BASE64)?;
    let mut stream = FakeStream::replying(message(SSH_AGENT_FAILURE, &[])?);

    // when
    let result = AgentClient::new(&mut stream).remove_key(&blob);

    // then
    assert!(matches!(result, Err(CoreError::AgentRefused { .. })));
    Ok(())
}

#[test]
fn given_any_agent_when_all_removed_then_remove_all_identities_is_sent() -> TestResult {
    // given
    let mut stream = FakeStream::replying(message(SSH_AGENT_SUCCESS, &[])?);

    // when
    AgentClient::new(&mut stream).remove_all_keys()?;

    // then
    assert_eq!(stream.sent, message(SSH_AGENTC_REMOVE_ALL_IDENTITIES, &[])?);
    Ok(())
}

#[test]
fn given_unexpected_reply_when_all_removed_then_reports_its_type() -> TestResult {
    // given
    let mut stream = FakeStream::replying(message(UNUSED_MESSAGE_TYPE, &[])?);

    // when
    let result = AgentClient::new(&mut stream).remove_all_keys();

    // then
    assert!(matches!(
        result,
        Err(CoreError::ReplyUnexpected {
            message_type: UNUSED_MESSAGE_TYPE,
            ..
        })
    ));
    Ok(())
}

#[test]
fn given_passphrase_when_locked_then_lock_carries_it() -> TestResult {
    // given
    let mut stream = FakeStream::replying(message(SSH_AGENT_SUCCESS, &[])?);

    // when
    AgentClient::new(&mut stream).lock(PASSPHRASE)?;

    // then
    assert_eq!(
        stream.sent,
        message(SSH_AGENTC_LOCK, &wire_string(PASSPHRASE)?)?
    );
    Ok(())
}

#[test]
fn given_agent_already_locked_when_locked_then_refused() -> TestResult {
    // given
    let mut stream = FakeStream::replying(message(SSH_AGENT_FAILURE, &[])?);

    // when
    let result = AgentClient::new(&mut stream).lock(PASSPHRASE);

    // then
    assert!(matches!(result, Err(CoreError::AgentRefused { .. })));
    Ok(())
}

#[test]
fn given_passphrase_when_unlocked_then_unlock_carries_it() -> TestResult {
    // given
    let mut stream = FakeStream::replying(message(SSH_AGENT_SUCCESS, &[])?);

    // when
    AgentClient::new(&mut stream).unlock(PASSPHRASE)?;

    // then
    assert_eq!(
        stream.sent,
        message(SSH_AGENTC_UNLOCK, &wire_string(PASSPHRASE)?)?
    );
    Ok(())
}

#[test]
fn given_wrong_passphrase_when_unlocked_then_refused() -> TestResult {
    // given
    let mut stream = FakeStream::replying(message(SSH_AGENT_FAILURE, &[])?);

    // when
    let result = AgentClient::new(&mut stream).unlock(PASSPHRASE);

    // then
    assert!(matches!(result, Err(CoreError::AgentRefused { .. })));
    Ok(())
}
