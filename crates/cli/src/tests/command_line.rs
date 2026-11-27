use crate::elevation::command_line::{NUL, command_line};

use std::ffi::OsString;

/// Builds the command line for `args` and decodes it back to text, without
/// its closing NUL.
fn joined(args: &[&str]) -> String {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let line = command_line(&args);
    let text = line.strip_suffix(&[NUL]).unwrap_or(&line);
    String::from_utf16_lossy(text)
}

#[test]
fn given_plain_arguments_when_joined_then_separated_by_spaces() {
    // given
    let args = ["autostart", "on", "--elevate"];

    // when
    let line = joined(&args);

    // then
    assert_eq!(line, "autostart on --elevate");
}

#[test]
fn given_argument_with_space_when_joined_then_quoted() {
    // given
    let args = [r"C:\Program Files\key"];

    // when
    let line = joined(&args);

    // then
    assert_eq!(line, r#""C:\Program Files\key""#);
}

#[test]
fn given_empty_argument_when_joined_then_empty_quotes() {
    // given
    let args = ["start", ""];

    // when
    let line = joined(&args);

    // then
    assert_eq!(line, r#"start """#);
}

#[test]
fn given_quotation_mark_when_joined_then_escaped() {
    // given
    let args = [r#"say "hi""#];

    // when
    let line = joined(&args);

    // then
    assert_eq!(line, r#""say \"hi\"""#);
}

#[test]
fn given_backslashes_before_quotation_mark_when_joined_then_doubled_and_escaped() {
    // given
    let args = [r#"a\\"b c"#];

    // when
    let line = joined(&args);

    // then
    assert_eq!(line, r#""a\\\\\"b c""#);
}

#[test]
fn given_trailing_backslash_in_quoted_argument_when_joined_then_doubled() {
    // given
    let args = [r"C:\some dir\"];

    // when
    let line = joined(&args);

    // then
    assert_eq!(line, r#""C:\some dir\\""#);
}

#[test]
fn given_backslashes_without_quoting_when_joined_then_left_alone() {
    // given
    let args = [r"C:\keys\id_ed25519"];

    // when
    let line = joined(&args);

    // then
    assert_eq!(line, r"C:\keys\id_ed25519");
}
