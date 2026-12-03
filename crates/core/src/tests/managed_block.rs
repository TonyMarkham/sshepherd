use crate::{Error as CoreError, ManagedBlock, tests::test_key::TestResult};

/// The block's start marker. It must match `START_MARKER` in
/// `crates/core/src/ssh_config/managed_block.rs`.
const START_MARKER: &str = "# sshepherd: start of managed block";

/// The block's end marker. It must match `END_MARKER` in
/// `crates/core/src/ssh_config/managed_block.rs`.
const END_MARKER: &str = "# sshepherd: end of managed block";

/// The line `config` keeps in its block.
const IDENTITY_AGENT_LINE: &str = "IdentityAgent //./pipe/openssh-ssh-agent";

/// A line an older or hand-edited block might hold instead.
const OTHER_IDENTITY_AGENT_LINE: &str = r"IdentityAgent \\.\pipe\other-agent";

/// A line of the user's own, before any block.
const USER_LINE_BEFORE: &str = "Host github.com";

/// Another line of the user's own, after the block.
const USER_LINE_AFTER: &str = "    User git";

/// The byte order mark some Windows editors put at the start of a file.
const BYTE_ORDER_MARK: &str = "\u{feff}";

/// The block `config` writes.
fn block() -> ManagedBlock {
    ManagedBlock::new(vec![IDENTITY_AGENT_LINE.to_owned()])
}

/// `lines` joined with `ending` after each one.
fn text(lines: &[&str], ending: &str) -> String {
    lines.iter().map(|line| format!("{line}{ending}")).collect()
}

#[test]
fn given_empty_text_when_applied_then_block_alone_with_line_ending() -> TestResult {
    // given
    let existing = "";

    // when
    let applied = block().apply_to(existing)?;

    // then
    assert_eq!(
        applied,
        text(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER], "\n")
    );
    Ok(())
}

#[test]
fn given_text_without_block_when_applied_then_block_and_empty_line_come_first() -> TestResult {
    // given
    let existing = text(&[USER_LINE_BEFORE, USER_LINE_AFTER], "\n");

    // when
    let applied = block().apply_to(&existing)?;

    // then
    let expected = text(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER, ""], "\n") + &existing;
    assert_eq!(applied, expected);
    Ok(())
}

#[test]
fn given_text_with_other_block_when_applied_then_only_block_is_replaced_in_place() -> TestResult {
    // given
    let existing = text(
        &[
            USER_LINE_BEFORE,
            START_MARKER,
            OTHER_IDENTITY_AGENT_LINE,
            END_MARKER,
            USER_LINE_AFTER,
        ],
        "\n",
    );

    // when
    let applied = block().apply_to(&existing)?;

    // then
    let expected = text(
        &[
            USER_LINE_BEFORE,
            START_MARKER,
            IDENTITY_AGENT_LINE,
            END_MARKER,
            USER_LINE_AFTER,
        ],
        "\n",
    );
    assert_eq!(applied, expected);
    Ok(())
}

#[test]
fn given_text_with_current_block_when_applied_then_unchanged() -> TestResult {
    // given
    let existing = text(
        &[
            START_MARKER,
            IDENTITY_AGENT_LINE,
            END_MARKER,
            "",
            USER_LINE_BEFORE,
        ],
        "\n",
    );

    // when
    let applied = block().apply_to(&existing)?;

    // then
    assert_eq!(applied, existing);
    Ok(())
}

#[test]
fn given_crlf_text_without_block_when_applied_then_block_uses_crlf() -> TestResult {
    // given
    let existing = text(&[USER_LINE_BEFORE, USER_LINE_AFTER], "\r\n");

    // when
    let applied = block().apply_to(&existing)?;

    // then
    let expected = text(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER, ""], "\r\n") + &existing;
    assert_eq!(applied, expected);
    Ok(())
}

#[test]
fn given_crlf_text_with_other_block_when_applied_then_replacement_uses_crlf() -> TestResult {
    // given
    let existing = text(
        &[
            START_MARKER,
            OTHER_IDENTITY_AGENT_LINE,
            END_MARKER,
            USER_LINE_AFTER,
        ],
        "\r\n",
    );

    // when
    let applied = block().apply_to(&existing)?;

    // then
    let expected = text(
        &[
            START_MARKER,
            IDENTITY_AGENT_LINE,
            END_MARKER,
            USER_LINE_AFTER,
        ],
        "\r\n",
    );
    assert_eq!(applied, expected);
    Ok(())
}

#[test]
fn given_start_marker_without_end_marker_when_found_or_applied_then_unterminated() {
    // given
    let existing = text(&[USER_LINE_BEFORE, START_MARKER, IDENTITY_AGENT_LINE], "\n");

    // when
    let found = block().find(&existing);
    let applied = block().apply_to(&existing);

    // then
    assert!(matches!(
        found,
        Err(CoreError::ManagedBlockUnterminated { .. })
    ));
    assert!(matches!(
        applied,
        Err(CoreError::ManagedBlockUnterminated { .. })
    ));
}

#[test]
fn given_text_with_and_without_block_when_found_then_lines_or_none() -> TestResult {
    // given
    let with_block = text(
        &[
            USER_LINE_BEFORE,
            START_MARKER,
            OTHER_IDENTITY_AGENT_LINE,
            END_MARKER,
        ],
        "\n",
    );
    let without_block = text(&[USER_LINE_BEFORE, USER_LINE_AFTER], "\n");

    // when
    let found = block().find(&with_block)?;
    let not_found = block().find(&without_block)?;

    // then
    assert_eq!(
        found,
        Some(vec![
            START_MARKER.to_owned(),
            OTHER_IDENTITY_AGENT_LINE.to_owned(),
            END_MARKER.to_owned(),
        ])
    );
    assert_eq!(not_found, None);
    Ok(())
}

#[test]
fn given_found_blocks_when_matched_then_only_the_current_one_matches() -> TestResult {
    // given
    let current = text(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER], "\r\n");
    let other = text(
        &[START_MARKER, OTHER_IDENTITY_AGENT_LINE, END_MARKER],
        "\r\n",
    );
    let found_current = block().find(&current)?.ok_or("no block found")?;
    let found_other = block().find(&other)?.ok_or("no block found")?;

    // when
    let current_matches = block().matches(&found_current);
    let other_matches = block().matches(&found_other);

    // then
    assert!(current_matches);
    assert!(!other_matches);
    Ok(())
}

#[test]
fn given_block_right_after_byte_order_mark_when_found_then_block_lines() -> TestResult {
    // given
    let existing = format!(
        "{BYTE_ORDER_MARK}{}",
        text(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER], "\r\n")
    );

    // when
    let found = block().find(&existing)?;

    // then
    assert_eq!(
        found,
        Some(vec![
            START_MARKER.to_owned(),
            IDENTITY_AGENT_LINE.to_owned(),
            END_MARKER.to_owned(),
        ])
    );
    Ok(())
}

#[test]
fn given_start_marker_without_end_after_byte_order_mark_when_found_then_unterminated() {
    // given
    let existing = format!(
        "{BYTE_ORDER_MARK}{}",
        text(&[START_MARKER, IDENTITY_AGENT_LINE, USER_LINE_BEFORE], "\n")
    );

    // when
    let found = block().find(&existing);

    // then
    assert!(matches!(
        found,
        Err(CoreError::ManagedBlockUnterminated { .. })
    ));
}

#[test]
fn given_text_with_byte_order_mark_and_no_block_when_applied_then_mark_stays_first() -> TestResult {
    // given
    let lines = text(&[USER_LINE_BEFORE, USER_LINE_AFTER], "\n");
    let existing = format!("{BYTE_ORDER_MARK}{lines}");

    // when
    let applied = block().apply_to(&existing)?;

    // then
    let expected = format!(
        "{BYTE_ORDER_MARK}{}{lines}",
        text(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER, ""], "\n")
    );
    assert_eq!(applied, expected);
    Ok(())
}
