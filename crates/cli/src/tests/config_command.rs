use crate::{
    commands::{
        config_action::ConfigAction,
        config_command::{config_action, config_in, managed_block, write},
    },
    error::Error as CliError,
    tests::fake_backend::FakeBackend,
};

use std::{
    error::Error as StdError,
    ffi::{OsStr, OsString},
    fs, io,
    path::Path,
    process::Command,
};

/// What a test that can fail returns.
type TestResult = Result<(), Box<dyn StdError>>;

/// Where the file is said to be. Nothing reads or writes it.
const CONFIG_PATH: &str = r"C:\Users\me\.ssh\config";

/// The block's start marker. It must match `START_MARKER` in
/// `crates/core/src/ssh_config/managed_block.rs`.
const START_MARKER: &str = "# sshepherd: start of managed block";

/// The block's end marker. It must match `END_MARKER` in
/// `crates/core/src/ssh_config/managed_block.rs`.
const END_MARKER: &str = "# sshepherd: end of managed block";

/// The line `config` keeps in its block.
const IDENTITY_AGENT_LINE: &str = "IdentityAgent //./pipe/openssh-ssh-agent";

/// A line a hand-edited block might hold instead.
const OTHER_IDENTITY_AGENT_LINE: &str = r"IdentityAgent \\.\pipe\pageant.x";

/// A line of the user's own.
const USER_LINE: &str = "Host github.com";

/// The byte order mark some Windows editors put at the start of a file.
const BYTE_ORDER_MARK: &str = "\u{feff}";

/// The name `config` writes to in a test folder.
const CONFIG_FILE_NAME: &str = "config";

/// `lines` as a `\r\n` file.
fn file(lines: &[&str]) -> String {
    lines.iter().map(|line| format!("{line}\r\n")).collect()
}

/// The names of the entries in `folder`, so a test can see that nothing was
/// left beside the file it wrote.
fn file_names(folder: &Path) -> io::Result<Vec<OsString>> {
    fs::read_dir(folder)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect()
}

#[test]
fn given_current_block_when_action_chosen_then_up_to_date() -> TestResult {
    // given
    let existing = file(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER, USER_LINE]);

    // when
    let action = config_action(Path::new(CONFIG_PATH), &existing, &managed_block(), false)?;

    // then
    assert_eq!(action, ConfigAction::UpToDate);
    Ok(())
}

#[test]
fn given_block_that_differs_when_action_chosen_then_update() -> TestResult {
    // given
    let existing = file(&[START_MARKER, OTHER_IDENTITY_AGENT_LINE, END_MARKER]);

    // when
    let action = config_action(Path::new(CONFIG_PATH), &existing, &managed_block(), true)?;

    // then
    assert_eq!(action, ConfigAction::Update);
    Ok(())
}

#[test]
fn given_no_block_and_ssh_finds_agent_when_action_chosen_then_nothing_to_add() -> TestResult {
    // given
    let existing = file(&[USER_LINE]);

    // when
    let action = config_action(Path::new(CONFIG_PATH), &existing, &managed_block(), true)?;

    // then
    assert_eq!(action, ConfigAction::NothingToAdd);
    Ok(())
}

#[test]
fn given_no_block_and_ssh_misses_agent_when_action_chosen_then_add() -> TestResult {
    // given
    let existing = file(&[USER_LINE]);

    // when
    let action = config_action(Path::new(CONFIG_PATH), &existing, &managed_block(), false)?;

    // then
    assert_eq!(action, ConfigAction::Add);
    Ok(())
}

#[test]
fn given_start_marker_without_end_when_action_chosen_then_block_unterminated() {
    // given
    let existing = file(&[START_MARKER, IDENTITY_AGENT_LINE, USER_LINE]);

    // when
    let action = config_action(Path::new(CONFIG_PATH), &existing, &managed_block(), false);

    // then
    assert!(matches!(
        action,
        Err(CliError::ConfigBlockUnterminated { .. })
    ));
}

#[test]
fn given_current_block_after_byte_order_mark_when_action_chosen_then_up_to_date() -> TestResult {
    // given
    let existing = format!(
        "{BYTE_ORDER_MARK}{}",
        file(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER, USER_LINE])
    );

    // when
    let action = config_action(Path::new(CONFIG_PATH), &existing, &managed_block(), false)?;

    // then
    assert_eq!(action, ConfigAction::UpToDate);
    Ok(())
}

#[test]
fn given_start_marker_without_end_after_byte_order_mark_when_action_chosen_then_block_unterminated()
{
    // given
    let existing = format!(
        "{BYTE_ORDER_MARK}{}",
        file(&[START_MARKER, IDENTITY_AGENT_LINE, USER_LINE])
    );

    // when
    let action = config_action(Path::new(CONFIG_PATH), &existing, &managed_block(), false);

    // then
    assert!(matches!(
        action,
        Err(CliError::ConfigBlockUnterminated { .. })
    ));
}

#[test]
fn given_existing_file_when_written_then_holds_only_new_contents_and_nothing_left_beside_it()
-> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    let path = folder.path().join(CONFIG_FILE_NAME);
    fs::write(&path, file(&[USER_LINE, USER_LINE, USER_LINE]))?;
    let contents = file(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER]);

    // when
    write(&path, &contents)?;

    // then
    assert_eq!(fs::read_to_string(&path)?, contents);
    assert_eq!(file_names(folder.path())?, [CONFIG_FILE_NAME]);
    Ok(())
}

#[test]
fn given_file_that_cannot_be_replaced_when_written_then_config_write_and_file_as_it_was()
-> TestResult {
    // given
    // Windows refuses to replace a read-only file, so the new contents are
    // written beside it and then can't take its place.
    let folder = tempfile::tempdir()?;
    let path = folder.path().join(CONFIG_FILE_NAME);
    let original = file(&[USER_LINE]);
    fs::write(&path, &original)?;
    make_read_only(&path)?;
    let contents = file(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER]);

    // when
    let written = write(&path, &contents);

    // then
    assert!(matches!(
        written,
        Err(CliError::ConfigWrite { path: failed, .. }) if failed == path
    ));
    assert_eq!(fs::read_to_string(&path)?, original);
    assert_eq!(file_names(folder.path())?, [CONFIG_FILE_NAME]);
    Ok(())
}

/// A backend for which `ssh` finds the agent, or misses it, as `finds` says.
fn ssh_finds_agent(finds: bool) -> FakeBackend {
    FakeBackend {
        ssh_finds_agent: Some(finds),
        ..FakeBackend::default()
    }
}

/// Makes the file at `path` read-only, so Windows refuses to replace it, and
/// any write `config` tried would fail.
fn make_read_only(path: &Path) -> io::Result<()> {
    let mut permissions = fs::metadata(path)?.permissions();
    permissions.set_readonly(true);
    fs::set_permissions(path, permissions)
}

#[test]
fn given_no_block_and_ssh_misses_agent_when_config_runs_then_block_added() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    let path = folder.path().join(CONFIG_FILE_NAME);
    fs::write(&path, file(&[USER_LINE]))?;

    // when
    config_in(&ssh_finds_agent(false), folder.path(), false)?;

    // then
    assert_eq!(
        fs::read_to_string(&path)?,
        file(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER, "", USER_LINE])
    );
    Ok(())
}

#[test]
fn given_no_file_and_ssh_misses_agent_when_config_runs_with_dry_run_then_nothing_written()
-> TestResult {
    // given
    let folder = tempfile::tempdir()?;

    // when
    config_in(&ssh_finds_agent(false), folder.path(), true)?;

    // then
    assert_eq!(file_names(folder.path())?, Vec::<OsString>::new());
    Ok(())
}

#[test]
fn given_block_that_differs_when_config_runs_with_dry_run_then_file_unchanged() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    let path = folder.path().join(CONFIG_FILE_NAME);
    let original = file(&[START_MARKER, OTHER_IDENTITY_AGENT_LINE, END_MARKER]);
    fs::write(&path, &original)?;

    // when
    config_in(&ssh_finds_agent(false), folder.path(), true)?;

    // then
    assert_eq!(fs::read_to_string(&path)?, original);
    assert_eq!(file_names(folder.path())?, [CONFIG_FILE_NAME]);
    Ok(())
}

#[test]
fn given_no_file_and_ssh_finds_agent_when_config_runs_then_nothing_written() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;

    // when
    config_in(&ssh_finds_agent(true), folder.path(), false)?;

    // then
    assert_eq!(file_names(folder.path())?, Vec::<OsString>::new());
    Ok(())
}

#[test]
fn given_current_block_in_file_that_cannot_be_replaced_when_config_runs_then_succeeds_unchanged()
-> TestResult {
    // given
    // A file that can't be replaced makes any write fail, so success shows
    // that none was tried.
    let folder = tempfile::tempdir()?;
    let path = folder.path().join(CONFIG_FILE_NAME);
    let original = file(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER, USER_LINE]);
    fs::write(&path, &original)?;
    make_read_only(&path)?;

    // when
    config_in(&ssh_finds_agent(false), folder.path(), false)?;

    // then
    assert_eq!(fs::read_to_string(&path)?, original);
    assert_eq!(file_names(folder.path())?, [CONFIG_FILE_NAME]);
    Ok(())
}

/// Windows' own tool for showing and changing a file's access list. It is in
/// `System32`, which is always on the `PATH`.
const ICACLS: &str = "icacls";

/// `icacls` arguments that drop a file's inherited entries, so its access
/// list is its own and no longer follows its folder's.
const DROP_INHERITED: &str = "/inheritance:r";

/// The `icacls` option that replaces what an account is granted.
const GRANT: &str = "/grant:r";

/// Full control for the built-in Users group, by its well-known SID. The
/// account running the tests is in it, so it can still read and replace the
/// file.
const USERS_FULL_CONTROL: &str = "*S-1-5-32-545:F";

/// Runs `icacls` with `arguments`, and returns what it printed.
fn icacls(arguments: &[&OsStr]) -> Result<String, Box<dyn StdError>> {
    let output = Command::new(ICACLS).args(arguments).output()?;
    if !output.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr).into_owned()).into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[test]
fn given_file_with_its_own_access_list_when_written_then_keeps_it() -> TestResult {
    // given
    // The file's access list is narrowed to its own, as users do to satisfy
    // OpenSSH, so it differs from the one a new file in the folder gets.
    let folder = tempfile::tempdir()?;
    let path = folder.path().join(CONFIG_FILE_NAME);
    fs::write(&path, file(&[USER_LINE]))?;
    icacls(&[
        path.as_os_str(),
        OsStr::new(DROP_INHERITED),
        OsStr::new(GRANT),
        OsStr::new(USERS_FULL_CONTROL),
    ])?;
    let before = icacls(&[path.as_os_str()])?;
    let contents = file(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER]);

    // when
    write(&path, &contents)?;

    // then
    assert_eq!(fs::read_to_string(&path)?, contents);
    assert_eq!(icacls(&[path.as_os_str()])?, before);
    Ok(())
}

#[test]
fn given_no_file_when_written_then_file_holds_contents() -> TestResult {
    // given
    let folder = tempfile::tempdir()?;
    let path = folder.path().join(CONFIG_FILE_NAME);
    let contents = file(&[START_MARKER, IDENTITY_AGENT_LINE, END_MARKER]);

    // when
    write(&path, &contents)?;

    // then
    assert_eq!(fs::read_to_string(&path)?, contents);
    Ok(())
}
