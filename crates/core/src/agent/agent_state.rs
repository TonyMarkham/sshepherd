use crate::Endpoint;

use std::fmt::{Display, Formatter, Result as FmtResult};

/// The word shown for [`AgentState::Stopped`].
const STOPPED_LABEL: &str = "stopped";

/// The word shown for [`AgentState::Starting`].
const STARTING_LABEL: &str = "starting";

/// The word shown for [`AgentState::Stopping`].
const STOPPING_LABEL: &str = "stopping";

/// The word shown for [`AgentState::Running`].
const RUNNING_LABEL: &str = "running";

/// Whether an installed agent is running.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AgentState {
    /// The agent is not running.
    Stopped,
    /// The agent has been asked to start and has not finished starting.
    Starting,
    /// The agent has been asked to stop and has not finished stopping.
    Stopping,
    /// The agent is running, and clients can reach it at this endpoint.
    Running(Endpoint),
}

impl Display for AgentState {
    /// Shows the state alone, without the endpoint of a running agent.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str(match self {
            Self::Stopped => STOPPED_LABEL,
            Self::Starting => STARTING_LABEL,
            Self::Stopping => STOPPING_LABEL,
            Self::Running(_) => RUNNING_LABEL,
        })
    }
}
