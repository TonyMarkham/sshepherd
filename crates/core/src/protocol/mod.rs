//! Talking to a running agent over the SSH agent protocol: the
//! [`AgentClient`], the connection it uses on each platform, and the reader
//! for the protocol's wire encoding.

pub(crate) mod agent_client;
mod agent_stream;
mod wire_reader;

pub use crate::protocol::{agent_client::AgentClient, agent_stream::AgentStream};

pub(crate) use crate::protocol::wire_reader::WireReader;
