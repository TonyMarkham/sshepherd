use crate::error::{Error as CliError, Result as CliResult};

use sshepherd_core::{
    AgentBackend, AgentStatus, DetectedAgent, Endpoint, SetupChange, SetupChangeKind,
};

use std::cell::RefCell;

/// A backend that answers from its fields, records the setup changes it is
/// asked to make, and fails everything else, so a test sees at once if the
/// code under test calls something it shouldn't.
#[derive(Debug, Default)]
pub(crate) struct FakeBackend {
    /// What `status` answers. `None` makes it fail.
    pub(crate) status: Option<AgentStatus>,
    /// What `ssh_finds_agent` answers. `None` makes it fail.
    pub(crate) ssh_finds_agent: Option<bool>,
    /// What `setup_changes` answers. `None` makes it fail.
    pub(crate) setup_changes: Option<Vec<SetupChange>>,
    /// The change `make_setup_change` fails on, if any.
    pub(crate) failing_change: Option<SetupChangeKind>,
    /// Every change `make_setup_change` was asked to make, in order,
    /// including the one that failed.
    pub(crate) attempted: RefCell<Vec<SetupChangeKind>>,
}

/// The error the fake gives for everything it doesn't answer.
fn refused() -> CliError {
    CliError::agent_disabled()
}

impl AgentBackend for FakeBackend {
    type Error = CliError;

    fn detect(&self) -> Vec<DetectedAgent> {
        Vec::new()
    }

    fn status(&self) -> CliResult<AgentStatus> {
        self.status.clone().ok_or_else(refused)
    }

    fn start(&self) -> CliResult<Endpoint> {
        Err(refused())
    }

    fn stop(&self) -> CliResult<()> {
        Err(refused())
    }

    fn enable(&self) -> CliResult<()> {
        Err(refused())
    }

    fn disable(&self) -> CliResult<()> {
        Err(refused())
    }

    fn set_autostart(&self, _enabled: bool) -> CliResult<()> {
        Err(refused())
    }

    fn ssh_finds_agent(&self) -> CliResult<bool> {
        self.ssh_finds_agent.ok_or_else(refused)
    }

    fn setup_changes(&self, _account: Option<&str>) -> CliResult<Vec<SetupChange>> {
        self.setup_changes.clone().ok_or_else(refused)
    }

    fn make_setup_change(&self, change: &SetupChangeKind) -> CliResult<()> {
        self.attempted.borrow_mut().push(change.clone());
        if self.failing_change.as_ref() == Some(change) {
            Err(refused())
        } else {
            Ok(())
        }
    }
}
