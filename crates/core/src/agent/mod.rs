//! What an agent backend controls and reports: the [`AgentBackend`] trait,
//! the agent's status, state and startup type, where clients reach it, and
//! the agents found on a machine.

mod agent_backend;
mod agent_kind;
mod agent_state;
mod agent_status;
mod detected_agent;
mod endpoint;
mod startup_type;

pub use crate::agent::{
    agent_backend::AgentBackend, agent_kind::AgentKind, agent_state::AgentState,
    agent_status::AgentStatus, detected_agent::DetectedAgent, endpoint::Endpoint,
    startup_type::StartupType,
};
