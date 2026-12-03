//! What an agent backend controls and reports: the [`AgentBackend`] trait,
//! the agent's status, state and startup type, where clients reach it, the
//! agents found on a machine, and the changes `setup` makes.

mod agent_backend;
mod agent_kind;
mod agent_state;
mod agent_status;
mod detected_agent;
mod endpoint;
mod setup_change;
mod setup_change_kind;
mod startup_type;

pub use crate::agent::{
    agent_backend::AgentBackend, agent_kind::AgentKind, agent_state::AgentState,
    agent_status::AgentStatus, detected_agent::DetectedAgent, endpoint::Endpoint,
    setup_change::SetupChange, setup_change_kind::SetupChangeKind, startup_type::StartupType,
};
