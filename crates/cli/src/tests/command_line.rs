use crate::{
    commands::{setup_arguments::SetupArguments, setup_command::relaunch_arguments},
    elevation::command_line::{NUL, command_line, elevated_arguments},
};

use sshepherd_core::{SetupChange, SetupChangeKind};

use std::ffi::OsString;

/// A user's SID, which `setup` hands its elevated copy.
const USER_SID: &str = "S-1-5-21-1-2-3-1001";

/// A process ID for the elevated copy to attach to.
const PARENT_ID: u32 = 4242;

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

#[test]
fn given_own_and_extra_arguments_when_elevated_arguments_built_then_extra_comes_before_attach_console()
 {
    // given
    let own = ["keys", "list", "--elevate"].map(OsString::from);
    let extra = ["--extra", "value"].map(OsString::from);

    // when
    let args = elevated_arguments(own, &extra, PARENT_ID);

    // then
    assert_eq!(
        args,
        [
            "keys",
            "list",
            "--elevate",
            "--extra",
            "value",
            "--attach-console",
            "4242"
        ]
        .map(OsString::from)
    );
}

#[test]
fn given_setup_relaunch_when_built_and_joined_then_account_comes_before_attach_console_unquoted() {
    // given
    let arguments = SetupArguments {
        dry_run: false,
        account: None,
    };
    let changes = [SetupChange::new(
        SetupChangeKind::AllowStop {
            account: USER_SID.to_owned(),
        },
        false,
    )];
    let own = ["setup", "--elevate"].map(OsString::from);

    // when
    let args = elevated_arguments(own, &relaunch_arguments(&arguments, &changes), PARENT_ID);
    let text: Vec<&str> = args.iter().filter_map(|arg| arg.to_str()).collect();
    let line = joined(&text);

    // then
    assert_eq!(
        line,
        "setup --elevate --account S-1-5-21-1-2-3-1001 --attach-console 4242"
    );
}
