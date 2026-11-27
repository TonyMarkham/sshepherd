use crate::backend::windows_backend::{agent_state, endpoint, poll_interval, startup_type};

use sshepherd_core::{AgentState, StartupType};

use std::time::Duration;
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
