use crate::backend::windows_backend::{
    agent_state, endpoint, poll_interval, setup_changes_for, startup_type, wait_for_pipe,
};

use sshepherd_core::{AgentState, SetupChange, SetupChangeKind, StartupType};

use std::{env, error::Error as StdError, fs::File, io, path::Path, thread, time::Duration};
use windows_service::service::{ServiceStartType, ServiceState};

#[test]
fn given_running_service_when_mapped_then_running_at_the_pipe() {
    // given
    let state = ServiceState::Running;

    // when
    let agent = agent_state(state);

    // then
    assert_eq!(agent, AgentState::Running(endpoint()));
}

#[test]
fn given_stopped_service_when_mapped_then_stopped() {
    // given
    let state = ServiceState::Stopped;

    // when
    let agent = agent_state(state);

    // then
    assert_eq!(agent, AgentState::Stopped);
}

#[test]
fn given_start_pending_service_when_mapped_then_starting() {
    // given
    let state = ServiceState::StartPending;

    // when
    let agent = agent_state(state);

    // then
    assert_eq!(agent, AgentState::Starting);
}

#[test]
fn given_stop_pending_service_when_mapped_then_stopping() {
    // given
    let state = ServiceState::StopPending;

    // when
    let agent = agent_state(state);

    // then
    assert_eq!(agent, AgentState::Stopping);
}

#[test]
fn given_disabled_start_type_when_mapped_then_disabled() {
    // given
    let start_type = ServiceStartType::Disabled;

    // when
    let startup = startup_type(start_type);

    // then
    assert_eq!(startup, StartupType::Disabled);
}

#[test]
fn given_on_demand_start_type_when_mapped_then_manual() {
    // given
    let start_type = ServiceStartType::OnDemand;

    // when
    let startup = startup_type(start_type);

    // then
    assert_eq!(startup, StartupType::Manual);
}

#[test]
fn given_auto_start_type_when_mapped_then_automatic() {
    // given
    let start_type = ServiceStartType::AutoStart;

    // when
    let startup = startup_type(start_type);

    // then
    assert_eq!(startup, StartupType::Automatic);
}

#[test]
fn given_no_wait_hint_when_polling_then_waits_one_second() {
    // given
    let wait_hint = Duration::ZERO;

    // when
    let interval = poll_interval(wait_hint);

    // then
    assert_eq!(interval, Duration::from_secs(1));
}

#[test]
fn given_moderate_wait_hint_when_polling_then_waits_a_tenth_of_it() {
    // given
    let wait_hint = Duration::from_secs(50);

    // when
    let interval = poll_interval(wait_hint);

    // then
    assert_eq!(interval, Duration::from_secs(5));
}

#[test]
fn given_long_wait_hint_when_polling_then_waits_ten_seconds() {
    // given
    let wait_hint = Duration::from_secs(600);

    // when
    let interval = poll_interval(wait_hint);

    // then
    assert_eq!(interval, Duration::from_secs(10));
}

/// A pipe name nothing serves.
const MISSING_PIPE: &str = r"\\.\pipe\sshepherd-test-pipe-nobody-serves";

#[test]
fn given_pipe_nobody_serves_when_waited_for_then_not_there() {
    // given
    let path = Path::new(MISSING_PIPE);

    // when
    let there = wait_for_pipe(path, Duration::ZERO);

    // then
    assert!(!there);
}

#[test]
fn given_path_that_exists_when_waited_for_then_there() -> Result<(), Box<dyn StdError>> {
    // given
    // The running test program exists, and Windows refuses to open it for
    // writing with something other than "not found", as it does a busy pipe.
    let path = env::current_exe()?;

    // when
    let there = wait_for_pipe(&path, Duration::ZERO);

    // then
    assert!(there);
    Ok(())
}

/// The name of the file that appears while `wait_for_pipe` waits.
const APPEARING_FILE_NAME: &str = "appearing-pipe";

/// How long after the wait starts the file appears: several of
/// `wait_for_pipe`'s 100 millisecond polls.
const APPEAR_AFTER: Duration = Duration::from_millis(300);

/// How long the test lets `wait_for_pipe` wait, far longer than
/// [`APPEAR_AFTER`], so only a wait that gives up early misses the file.
const APPEAR_WAIT_LIMIT: Duration = Duration::from_secs(5);

/// What the test says when the thread that makes the file panicked.
const MAKER_PANICKED: &str = "the thread that makes the file panicked";

#[test]
fn given_path_that_appears_while_waiting_when_waited_for_then_there()
-> Result<(), Box<dyn StdError>> {
    // given
    // `wait_for_pipe` opens any path, so a file that appears late stands in
    // for the agent's pipe appearing a moment after the service runs.
    let folder = tempfile::tempdir()?;
    let path = folder.path().join(APPEARING_FILE_NAME);
    let appearing = path.clone();
    let maker = thread::spawn(move || {
        thread::sleep(APPEAR_AFTER);
        File::create(appearing).map(drop)
    });

    // when
    let there = wait_for_pipe(&path, APPEAR_WAIT_LIMIT);

    // then
    maker
        .join()
        .map_err(|_| io::Error::other(MAKER_PANICKED))??;
    assert!(there);
    Ok(())
}

/// The agent service's default DACL, as `sc.exe sdshow ssh-agent` shows it
/// with only the DACL part. It gives no ACE to a user's own SID.
const DEFAULT_DACL: &str = "D:(A;;CCLCSWRPWPDTLOCRRC;;;SY)(A;;CCDCLCSWRPWPDTLOCRSDRCWDWO;;;BA)(A;;CCLCSWLOCRRC;;;IU)(A;;CCLCSWLOCRRC;;;SU)(A;;RP;;;AU)";

/// A user's SID, in the form `ConvertSidToStringSidW` writes.
const USER_SID: &str = "S-1-5-21-1-2-3-1001";

/// Turns no SID into another, so SIDs are compared only as text.
fn no_alias(_: &str) -> Option<String> {
    None
}

/// `setup`'s three changes for [`USER_SID`], each in place as given.
fn changes(enabled: bool, at_boot: bool, allows_stop: bool) -> Vec<SetupChange> {
    vec![
        SetupChange::new(SetupChangeKind::EnableAgent, enabled),
        SetupChange::new(SetupChangeKind::StartAtBoot, at_boot),
        SetupChange::new(
            SetupChangeKind::AllowStop {
                account: USER_SID.to_owned(),
            },
            allows_stop,
        ),
    ]
}

#[test]
fn given_disabled_service_with_default_dacl_when_listed_then_no_change_in_place() {
    // given
    let start_type = ServiceStartType::Disabled;

    // when
    let listed = setup_changes_for(start_type, DEFAULT_DACL, USER_SID.to_owned(), no_alias);

    // then
    assert_eq!(listed, changes(false, false, false));
}

#[test]
fn given_manual_service_when_listed_then_only_enabling_in_place() {
    // given
    let start_type = ServiceStartType::OnDemand;

    // when
    let listed = setup_changes_for(start_type, DEFAULT_DACL, USER_SID.to_owned(), no_alias);

    // then
    assert_eq!(listed, changes(true, false, false));
}

#[test]
fn given_automatic_service_whose_dacl_lets_user_stop_it_when_listed_then_every_change_in_place() {
    // given
    let dacl = format!("{DEFAULT_DACL}(A;;CCLCRPWP;;;{USER_SID})");

    // when
    let listed = setup_changes_for(
        ServiceStartType::AutoStart,
        &dacl,
        USER_SID.to_owned(),
        no_alias,
    );

    // then
    assert_eq!(listed, changes(true, true, true));
}
