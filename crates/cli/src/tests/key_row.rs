use crate::commands::key_row::{KeyRow, key_rows};

use sshepherd_core::{AgentKey, PublicKeyFile};

use std::{error::Error as StdError, path::Path};

/// The result every test here returns, so setup can use `?`.
type TestResult = Result<(), Box<dyn StdError>>;

/// A throwaway Ed25519 public key's `.pub` line. Its private half was
/// deleted as soon as it was made.
const FILE_KEY_LINE: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMBVm83fa0N0VZ28tBmm1fTKpy0Biq8U/3Hcxl9nfFRu test@sshepherd";

/// A `.pub` path with no private key beside it on disk.
const FILE_KEY_PATH: &str = "no-such-folder/id_ed25519.pub";

/// A comment the agent gives a key, different from the file's.
const AGENT_COMMENT: &str = "added by hand";

/// Key data the agent holds that matches no file: a type string and nothing
/// else, which is enough for a fingerprint.
const AGENT_ONLY_BLOB: &[u8] = b"\x00\x00\x00\x0bssh-ed25519";

/// The test key's file, parsed.
fn file_key() -> Result<PublicKeyFile, Box<dyn StdError>> {
    Ok(PublicKeyFile::parse(
        Path::new(FILE_KEY_PATH),
        FILE_KEY_LINE,
    )?)
}

/// The only row in `rows`.
fn only(rows: &[KeyRow]) -> Result<&KeyRow, Box<dyn StdError>> {
    match rows {
        [row] => Ok(row),
        _ => Err(format!("expected one row, got {}", rows.len()).into()),
    }
}

#[test]
fn given_file_the_agent_holds_when_merged_then_one_row_in_agent() -> TestResult {
    // given
    let file = file_key()?;
    let agent_key = AgentKey::from_wire(&file.blob, AGENT_COMMENT.as_bytes());

    // when
    let rows = key_rows(std::slice::from_ref(&file), &[agent_key]);

    // then
    let row = only(&rows)?;
    assert!(row.in_agent);
    assert_eq!(row.comment, file.comment);
    assert_eq!(row.file.as_deref(), Some(Path::new(FILE_KEY_PATH)));
    Ok(())
}

#[test]
fn given_file_the_agent_lacks_when_merged_then_one_row_not_in_agent() -> TestResult {
    // given
    let file = file_key()?;

    // when
    let rows = key_rows(&[file], &[]);

    // then
    assert!(!only(&rows)?.in_agent);
    Ok(())
}

#[test]
fn given_agent_key_with_no_file_when_merged_then_row_has_no_file() -> TestResult {
    // given
    let agent_key = AgentKey::from_wire(AGENT_ONLY_BLOB, AGENT_COMMENT.as_bytes());

    // when
    let rows = key_rows(&[], &[agent_key]);

    // then
    let row = only(&rows)?;
    assert!(row.in_agent);
    assert_eq!(row.file, None);
    assert_eq!(row.comment, AGENT_COMMENT);
    Ok(())
}

#[test]
fn given_file_and_other_agent_key_when_merged_then_file_row_comes_first() -> TestResult {
    // given
    let file = file_key()?;
    let agent_key = AgentKey::from_wire(AGENT_ONLY_BLOB, AGENT_COMMENT.as_bytes());

    // when
    let rows = key_rows(&[file], &[agent_key]);

    // then
    let in_agent: Vec<bool> = rows.iter().map(|row| row.in_agent).collect();
    assert_eq!(in_agent, [false, true]);
    Ok(())
}
