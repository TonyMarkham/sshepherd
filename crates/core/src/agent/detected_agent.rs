use crate::{AgentKind, Endpoint};

/// An SSH agent found on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DetectedAgent {
    /// Which program provides the agent.
    pub kind: AgentKind,
    /// Where clients connect to the agent.
    pub endpoint: Endpoint,
}

impl DetectedAgent {
    /// Describes an agent of the given kind that listens at the given
    /// endpoint.
    #[must_use]
    pub const fn new(kind: AgentKind, endpoint: Endpoint) -> Self {
        Self { kind, endpoint }
    }
}
