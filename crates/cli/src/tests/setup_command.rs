use crate::{
    commands::{
        invocation::Invocation,
        setup_arguments::SetupArguments,
        setup_command::{
            change_lines, make_changes, relaunch_arguments, setup_change_words, setup_step,
        },
        setup_step::SetupStep,
    },
    error::{Error as CliError, Result as CliResult},
    tests::fake_backend::FakeBackend,
};

use sshepherd_core::{SetupChange, SetupChangeKind};

use std::{error::Error as StdError, ffi::OsString};

/// What a test that can fail returns.
type TestResult = Result<(), Box<dyn StdError>>;

/// A user's SID, which `AllowStop` carries.
const USER_SID: &str = "S-1-5-21-1-2-3-1001";

/// Another account's SID, as a user might give with `--account`.
const OTHER_SID: &str = "S-1-5-21-1-2-3-1002";

/// The flag `setup` hands the elevated copy, with the account after it.
const ACCOUNT_ARGUMENT: &str = "--account";

/// `setup`'s three changes, each in place or not as `in_place` says.
fn changes(in_place: [bool; 3]) -> Vec<SetupChange> {
    let [enable, boot, stop] = in_place;
    vec![
        SetupChange::new(SetupChangeKind::EnableAgent, enable),
        SetupChange::new(SetupChangeKind::StartAtBoot, boot),
        SetupChange::new(
            SetupChangeKind::AllowStop {
                account: USER_SID.to_owned(),
            },
            stop,
        ),
    ]
}

/// How sshepherd was started.
const fn invocation(elevate: bool, relaunched: bool) -> Invocation {
    Invocation {
        elevate,
        relaunched,
    }
}

/// An elevation check that must not be made: it fails, so a step that asks
/// it comes back as an error.
fn must_not_ask() -> CliResult<bool> {
    Err(CliError::agent_disabled())
}

#[test]
fn given_each_change_when_worded_then_setup_words() {
    // given
    let kinds = [
        SetupChangeKind::EnableAgent,
        SetupChangeKind::StartAtBoot,
        SetupChangeKind::AllowStop {
            account: USER_SID.to_owned(),
        },
    ];

    // when
    let words = kinds.each_ref().map(setup_change_words);

    // then
    assert_eq!(
        words,
        [
            "enable the SSH agent",
            "start the SSH agent at boot",
            "let you stop the SSH agent without administrator rights",
        ]
    );
}

#[test]
fn given_copy_not_relaunched_when_changes_listed_then_one_line_each_in_order() {
    // given
    let changes = changes([false, true, false]);

    // when
    let lines = change_lines(&changes, &invocation(true, false));

    // then
    assert_eq!(
        lines,
        [
            "will change: enable the SSH agent",
            "already in place: start the SSH agent at boot",
            "will change: let you stop the SSH agent without administrator rights",
        ]
    );
}

#[test]
fn given_relaunched_copy_when_changes_listed_then_no_lines() {
    // given
    let changes = changes([false, true, false]);

    // when
    let lines = change_lines(&changes, &invocation(true, true));

    // then
    assert!(lines.is_empty());
}

#[test]
fn given_relaunched_copy_when_step_chosen_then_makes_changes_without_asking_elevation() -> TestResult
{
    // given
    let changes = changes([false, false, false]);

    // when
    let step = setup_step(&changes, false, &invocation(true, true), must_not_ask)?;

    // then
    assert_eq!(step, SetupStep::MakeChanges);
    Ok(())
}

#[test]
fn given_every_change_in_place_when_step_chosen_with_elevate_then_all_in_place_without_asking_elevation()
-> TestResult {
    // given
    let changes = changes([true, true, true]);

    // when
    let step = setup_step(&changes, false, &invocation(true, false), must_not_ask)?;

    // then
    assert_eq!(step, SetupStep::AllInPlace);
    Ok(())
}

#[test]
fn given_dry_run_with_elevate_when_step_chosen_then_dry_run_without_asking_elevation() -> TestResult
{
    // given
    let changes = changes([false, true, false]);

    // when
    let step = setup_step(&changes, true, &invocation(true, false), must_not_ask)?;

    // then
    assert_eq!(step, SetupStep::DryRun);
    Ok(())
}

#[test]
fn given_change_needed_and_not_elevated_without_elevate_when_step_chosen_then_needs_elevation() {
    // given
    let changes = changes([true, true, false]);

    // when
    let step = setup_step(&changes, false, &invocation(false, false), || Ok(false));

    // then
    assert!(matches!(step, Err(CliError::NeedsElevation { .. })));
}

#[test]
fn given_change_needed_and_not_elevated_with_elevate_when_step_chosen_then_relaunch() -> TestResult
{
    // given
    let changes = changes([true, true, false]);

    // when
    let step = setup_step(&changes, false, &invocation(true, false), || Ok(false))?;

    // then
    assert_eq!(step, SetupStep::Relaunch);
    Ok(())
}

#[test]
fn given_change_needed_and_already_elevated_without_elevate_when_step_chosen_then_makes_changes()
-> TestResult {
    // given
    let changes = changes([true, true, false]);

    // when
    let step = setup_step(&changes, false, &invocation(false, false), || Ok(true))?;

    // then
    assert_eq!(step, SetupStep::MakeChanges);
    Ok(())
}

#[test]
fn given_no_account_argument_when_relaunch_arguments_built_then_account_of_allow_stop() {
    // given
    let arguments = SetupArguments {
        dry_run: false,
        account: None,
    };

    // when
    let extra = relaunch_arguments(&arguments, &changes([false, false, false]));

    // then
    assert_eq!(
        extra,
        [OsString::from(ACCOUNT_ARGUMENT), OsString::from(USER_SID)]
    );
}

#[test]
fn given_account_argument_when_relaunch_arguments_built_then_nothing_added() {
    // given
    let arguments = SetupArguments {
        dry_run: false,
        account: Some(OTHER_SID.to_owned()),
    };

    // when
    let extra = relaunch_arguments(&arguments, &changes([false, false, false]));

    // then
    assert!(extra.is_empty());
}

#[test]
fn given_some_changes_in_place_when_changes_made_then_only_the_others_in_order() -> TestResult {
    // given
    let backend = FakeBackend::default();
    let changes = changes([false, true, false]);

    // when
    make_changes(&backend, &changes)?;

    // then
    assert_eq!(
        *backend.attempted.borrow(),
        [
            SetupChangeKind::EnableAgent,
            SetupChangeKind::AllowStop {
                account: USER_SID.to_owned(),
            },
        ]
    );
    Ok(())
}

#[test]
fn given_change_that_fails_when_changes_made_then_stops_there_naming_it() {
    // given
    let backend = FakeBackend {
        failing_change: Some(SetupChangeKind::StartAtBoot),
        ..FakeBackend::default()
    };
    let changes = changes([false, false, false]);

    // when
    let result = make_changes(&backend, &changes);

    // then
    assert!(matches!(
        result,
        Err(CliError::SetupStopped {
            change: "start the SSH agent at boot",
            ..
        })
    ));
    assert_eq!(
        *backend.attempted.borrow(),
        [SetupChangeKind::EnableAgent, SetupChangeKind::StartAtBoot]
    );
}
