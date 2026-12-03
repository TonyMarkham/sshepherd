//! The platform-neutral parts of sshepherd: the [`AgentBackend`] trait that
//! each operating system implements, the types it reports, the
//! [`AgentClient`] that speaks the SSH agent protocol to a running agent, the
//! [`KeyFileScan`] that finds key files on disk, the [`ManagedBlock`] that
//! sshepherd keeps in `~/.ssh/config`, and this crate's error type.

#![deny(missing_docs)]

mod agent;
mod error;
mod keys;
mod protocol;
mod ssh_config;
#[cfg(test)]
mod tests;

pub use crate::{
    agent::{
        AgentBackend, AgentKind, AgentState, AgentStatus, DetectedAgent, Endpoint, SetupChange,
        SetupChangeKind, StartupType,
    },
    error::{Error, Result},
    keys::{AgentKey, KeyFileScan, KeyFingerprint, KeyType, PublicKeyFile},
    protocol::{AgentClient, AgentStream},
    ssh_config::ManagedBlock,
};
