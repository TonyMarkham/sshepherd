use crate::{
    commands::{
        invocation::Invocation,
        setup_arguments::{ACCOUNT_FLAG, SetupArguments},
        setup_step::SetupStep,
    },
    elevation::{is_elevated, relaunch_elevated},
    error::{Error as CliError, Result as CliResult},
};

use sshepherd_core::{AgentBackend, SetupChange, SetupChangeKind};
use sshepherd_platform::Operation;

use std::{ffi::OsString, process::ExitCode};

/// What a long flag starts with on the command line, before its name.
const LONG_FLAG_PREFIX: &str = "--";

/// `setup`'s words for [`SetupChangeKind::EnableAgent`].
const ENABLE_AGENT_WORDS: &str = "enable the SSH agent";

/// `setup`'s words for [`SetupChangeKind::StartAtBoot`].
const START_AT_BOOT_WORDS: &str = "start the SSH agent at boot";

/// `setup`'s words for [`SetupChangeKind::AllowStop`].
const ALLOW_STOP_WORDS: &str = "let you stop the SSH agent without administrator rights";

/// `setup`'s words for a change this version of sshepherd doesn't know.
const UNKNOWN_CHANGE_WORDS: &str = "an unknown change";

/// What `setup` prints before a change it is going to make.
const WILL_CHANGE_PREFIX: &str = "will change:";

/// What `setup` prints before a change the machine already has.
const ALREADY_IN_PLACE_PREFIX: &str = "already in place:";

/// What `setup` prints before a change once it has made it.
const CHANGED_PREFIX: &str = "changed:";

/// What `setup --dry-run` says instead of making the changes.
const DRY_RUN_MESSAGE: &str = "nothing changed, because of --dry-run";

/// Makes the changes that let day-to-day commands run without administrator
/// rights, asking for those rights once, and returns the exit code.
///
/// The copy that isn't elevated lists the changes, then relaunches itself
/// elevated with the account they are for. The elevated copy, which the
/// relaunch marks, makes them without listing them again.
pub(crate) fn setup<B>(
    backend: &B,
    arguments: &SetupArguments,
    invocation: &Invocation,
) -> CliResult<ExitCode>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let changes = backend.setup_changes(arguments.account.as_deref())?;
    for line in change_lines(&changes, invocation) {
        println!("{line}");
    }
    match setup_step(&changes, arguments.dry_run, invocation, is_elevated)? {
        SetupStep::AllInPlace => {}
        SetupStep::DryRun => println!("{DRY_RUN_MESSAGE}"),
        SetupStep::Relaunch => {
            return relaunch_elevated(&relaunch_arguments(arguments, &changes));
        }
        SetupStep::MakeChanges => make_changes(backend, &changes)?,
    }
    Ok(ExitCode::SUCCESS)
}

/// The lines `setup` prints to list `changes` before it makes any: one per
/// change, in order, saying whether it will be made or is already in place.
/// The elevated copy a relaunch started gets none, because the copy that
/// started it has listed them already.
pub(crate) fn change_lines(changes: &[SetupChange], invocation: &Invocation) -> Vec<String> {
    if invocation.relaunched {
        return Vec::new();
    }
    changes
        .iter()
        .map(|change| {
            let prefix = if change.in_place {
                ALREADY_IN_PLACE_PREFIX
            } else {
                WILL_CHANGE_PREFIX
            };
            format!("{prefix} {}", setup_change_words(&change.kind))
        })
        .collect()
}

/// What `setup` does once it has listed `changes`.
///
/// The elevated copy a relaunch started makes the changes at once. Otherwise
/// nothing happens when every change is in place or with `dry_run`, and
/// `is_elevated` is asked only after those two, so neither needs
/// administrator rights. A process that has them makes the changes itself;
/// one that doesn't relaunches with `--elevate`.
///
/// # Errors
///
/// Returns [`CliError::NeedsElevation`] when a change is needed, this
/// process isn't elevated and `--elevate` wasn't given, and any error from
/// `is_elevated`.
pub(crate) fn setup_step(
    changes: &[SetupChange],
    dry_run: bool,
    invocation: &Invocation,
    is_elevated: impl FnOnce() -> CliResult<bool>,
) -> CliResult<SetupStep> {
    if invocation.relaunched {
        return Ok(SetupStep::MakeChanges);
    }
    if changes.iter().all(|change| change.in_place) {
        return Ok(SetupStep::AllInPlace);
    }
    if dry_run {
        return Ok(SetupStep::DryRun);
    }
    if is_elevated()? {
        return Ok(SetupStep::MakeChanges);
    }
    if invocation.elevate {
        Ok(SetupStep::Relaunch)
    } else {
        Err(CliError::needs_elevation(Operation::Setup))
    }
}

/// Makes each change in `changes` that isn't in place, in order, saying so
/// after each one.
///
/// # Errors
///
/// Returns [`CliError::SetupStopped`] for the first change that fails, after
/// the lines for the changes already made. The changes after it are not
/// tried.
pub(crate) fn make_changes<B>(backend: &B, changes: &[SetupChange]) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    for change in changes.iter().filter(|change| !change.in_place) {
        let words = setup_change_words(&change.kind);
        backend
            .make_setup_change(&change.kind)
            .map_err(|source| CliError::setup_stopped(words, &CliError::from(source)))?;
        println!("{CHANGED_PREFIX} {words}");
    }
    Ok(())
}

/// `setup`'s words for the change `kind`.
pub(crate) fn setup_change_words(kind: &SetupChangeKind) -> &'static str {
    match kind {
        SetupChangeKind::EnableAgent => ENABLE_AGENT_WORDS,
        SetupChangeKind::StartAtBoot => START_AT_BOOT_WORDS,
        SetupChangeKind::AllowStop { .. } => ALLOW_STOP_WORDS,
        // `SetupChangeKind` may gain kinds that this version can't name.
        _ => UNKNOWN_CHANGE_WORDS,
    }
}

/// What the elevated copy gets besides the user's own arguments: the
/// account the changes are for, unless the user's arguments already name
/// one.
pub(crate) fn relaunch_arguments(
    arguments: &SetupArguments,
    changes: &[SetupChange],
) -> Vec<OsString> {
    if arguments.account.is_some() {
        return Vec::new();
    }
    changes
        .iter()
        .find_map(|change| match &change.kind {
            SetupChangeKind::AllowStop { account } => Some(vec![
                OsString::from(format!("{LONG_FLAG_PREFIX}{ACCOUNT_FLAG}")),
                OsString::from(account),
            ]),
            _ => None,
        })
        .unwrap_or_default()
}
