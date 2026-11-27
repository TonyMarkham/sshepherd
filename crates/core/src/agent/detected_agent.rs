use crate::{AgentKind, Endpoint};

/// An SSH agent found on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DetectedAgent {
    /// Which program provides the agent.
    pub kind: AgentKind,
    /// Where clients connect to the agent.
    pub endpoint: Endpoint,
    /// The file name of the program serving the endpoint, such as
    /// `KeeAgent.exe`, when it is known and no [`AgentKind`] names it.
    pub program: Option<String>,
    /// Whether the endpoint accepted a connection when it was checked.
    pub answers: bool,
    /// Whether this is the agent `ssh` uses, given its configuration and
    /// environment.
    pub used_by_ssh: bool,
}

impl DetectedAgent {
    /// Describes an agent of `kind` at `endpoint`, which `answers` says
    /// accepted a connection. It names no program, and is not yet marked as
    /// the one `ssh` uses.
    #[must_use]
    pub const fn new(kind: AgentKind, endpoint: Endpoint, answers: bool) -> Self {
        Self {
            kind,
            endpoint,
            program: None,
            answers,
            used_by_ssh: false,
        }
    }

    /// This agent, with `program` as the file name of the program serving
    /// it.
    #[must_use]
    pub fn with_program(mut self, program: Option<String>) -> Self {
        self.program = program;
        self
    }

    /// This agent, marked as the one `ssh` uses or not.
    #[must_use]
    pub const fn with_used_by_ssh(mut self, used_by_ssh: bool) -> Self {
        self.used_by_ssh = used_by_ssh;
        self
    }
}
