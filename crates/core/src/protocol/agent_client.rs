use crate::{
    AgentKey, AgentStream, Endpoint,
    error::{Error as CoreError, Result as CoreResult},
    protocol::WireReader,
};

use std::io::{Read, Write};
use zeroize::Zeroizing;

/// The agent's reply to a request it could not carry out. Message numbers
/// come from the "Message numbers" section of the IETF draft "SSH Agent
/// Protocol" (draft-miller-ssh-agent), which OpenSSH implements.
pub(crate) const SSH_AGENT_FAILURE: u8 = 5;

/// The agent's reply to a request it carried out. See
/// [`SSH_AGENT_FAILURE`] for where message numbers come from.
pub(crate) const SSH_AGENT_SUCCESS: u8 = 6;

/// The request for the list of keys the agent holds. See
/// [`SSH_AGENT_FAILURE`] for where message numbers come from.
pub(crate) const SSH_AGENTC_REQUEST_IDENTITIES: u8 = 11;

/// The agent's reply listing the keys it holds. See [`SSH_AGENT_FAILURE`]
/// for where message numbers come from.
pub(crate) const SSH_AGENT_IDENTITIES_ANSWER: u8 = 12;

/// The request to remove one key, named by its public key. See
/// [`SSH_AGENT_FAILURE`] for where message numbers come from.
pub(crate) const SSH_AGENTC_REMOVE_IDENTITY: u8 = 18;

/// The request to remove every key. See [`SSH_AGENT_FAILURE`] for where
/// message numbers come from.
pub(crate) const SSH_AGENTC_REMOVE_ALL_IDENTITIES: u8 = 19;

/// The request to lock the agent with a passphrase. See
/// [`SSH_AGENT_FAILURE`] for where message numbers come from.
pub(crate) const SSH_AGENTC_LOCK: u8 = 22;

/// The request to unlock the agent with the passphrase it was locked with.
/// See [`SSH_AGENT_FAILURE`] for where message numbers come from.
pub(crate) const SSH_AGENTC_UNLOCK: u8 = 23;

/// The longest reply accepted from an agent, in bytes. It is OpenSSH's own
/// limit, `AGENT_MAX_LEN` in its `ssh-agent.c`, so no reply OpenSSH's agent
/// sends is refused.
pub(crate) const MAX_REPLY_LENGTH: usize = 256 * 1024;

/// The size of a message's type field, which the length prefix counts.
const MESSAGE_TYPE_SIZE: usize = size_of::<u8>();

/// The size of the length prefix in front of every message.
const LENGTH_PREFIX_SIZE: usize = size_of::<u32>();

/// Talks to an SSH agent over the agent protocol.
///
/// Each request is sent as a `uint32` length, then a message type byte and
/// its contents, and each reply comes back the same way.
#[derive(Debug)]
pub struct AgentClient<S> {
    /// The connection to the agent.
    stream: S,
}

impl AgentClient<AgentStream> {
    /// Connects to the agent at `endpoint`.
    ///
    /// # Errors
    ///
    /// Returns an error if the agent cannot be reached, or if `endpoint` is
    /// a kind this platform cannot connect to: a named pipe off Windows, or a
    /// Unix socket on Windows.
    pub fn connect(endpoint: &Endpoint) -> CoreResult<Self> {
        let stream = match endpoint {
            Endpoint::NamedPipe(_) => open_named_pipe(endpoint)?,
            Endpoint::UnixSocket(_) => open_unix_socket(endpoint)?,
        };
        Ok(Self::new(stream))
    }
}

impl<S> AgentClient<S>
where
    S: Read + Write,
{
    /// Talks to an agent over an already open `stream`.
    pub(crate) const fn new(stream: S) -> Self {
        Self { stream }
    }

    /// Lists the keys the agent holds.
    ///
    /// # Errors
    ///
    /// Returns an error if the request cannot be sent, the agent refuses it,
    /// or its reply cannot be read or is malformed.
    pub fn list_keys(&mut self) -> CoreResult<Vec<AgentKey>> {
        let reply = self.request(SSH_AGENTC_REQUEST_IDENTITIES, &[])?;
        let mut reader = WireReader::new(&reply);
        match reader.read_u8() {
            Some(SSH_AGENT_IDENTITIES_ANSWER) => {}
            Some(SSH_AGENT_FAILURE) => return Err(CoreError::agent_refused()),
            Some(other) => return Err(CoreError::reply_unexpected(other)),
            None => return Err(CoreError::reply_truncated()),
        }
        let count = reader.read_u32().ok_or_else(CoreError::reply_truncated)?;
        // The count comes from the agent, so nothing is reserved for it up
        // front. A false count runs out of data and fails instead.
        let mut keys = Vec::new();
        for _ in 0..count {
            let blob = reader
                .read_string()
                .ok_or_else(CoreError::reply_truncated)?;
            let comment = reader
                .read_string()
                .ok_or_else(CoreError::reply_truncated)?;
            keys.push(AgentKey::from_wire(blob, comment));
        }
        Ok(keys)
    }

    /// Removes the key whose public key, in wire encoding, is `blob`.
    ///
    /// # Errors
    ///
    /// Returns an error if the request cannot be sent, the agent refuses it
    /// (as it does for a key it does not hold), or its reply cannot be read
    /// or is not a success.
    pub fn remove_key(&mut self, blob: &[u8]) -> CoreResult<()> {
        let contents = wire_string(blob)?;
        let reply = self.request(SSH_AGENTC_REMOVE_IDENTITY, &contents)?;
        expect_success(&reply)
    }

    /// Removes every key the agent holds.
    ///
    /// # Errors
    ///
    /// Returns an error if the request cannot be sent, the agent refuses it,
    /// or its reply cannot be read or is not a success.
    pub fn remove_all_keys(&mut self) -> CoreResult<()> {
        let reply = self.request(SSH_AGENTC_REMOVE_ALL_IDENTITIES, &[])?;
        expect_success(&reply)
    }

    /// Locks the agent with `passphrase`. A locked agent keeps its keys but
    /// lists none and signs nothing until it is unlocked with the same
    /// passphrase.
    ///
    /// # Errors
    ///
    /// Returns an error if the request cannot be sent, the agent refuses it
    /// (as OpenSSH's agent does when it is already locked), or its reply
    /// cannot be read or is not a success.
    pub fn lock(&mut self, passphrase: &[u8]) -> CoreResult<()> {
        let contents = Zeroizing::new(wire_string(passphrase)?);
        let reply = self.request(SSH_AGENTC_LOCK, &contents)?;
        expect_success(&reply)
    }

    /// Unlocks the agent with `passphrase`, the one it was locked with.
    ///
    /// # Errors
    ///
    /// Returns an error if the request cannot be sent, the agent refuses it
    /// (as it does for a wrong passphrase, or when it is not locked), or its
    /// reply cannot be read or is not a success.
    pub fn unlock(&mut self, passphrase: &[u8]) -> CoreResult<()> {
        let contents = Zeroizing::new(wire_string(passphrase)?);
        let reply = self.request(SSH_AGENTC_UNLOCK, &contents)?;
        expect_success(&reply)
    }

    /// Sends one request and returns the agent's reply, without its length
    /// prefix.
    fn request(&mut self, message_type: u8, contents: &[u8]) -> CoreResult<Vec<u8>> {
        self.send(message_type, contents)?;
        self.receive()
    }

    /// Sends one message. The copy built for sending is wiped afterwards,
    /// because the contents may be a passphrase.
    fn send(&mut self, message_type: u8, contents: &[u8]) -> CoreResult<()> {
        let length = contents
            .len()
            .checked_add(MESSAGE_TYPE_SIZE)
            .and_then(|length| u32::try_from(length).ok())
            .ok_or_else(CoreError::request_too_long)?;
        let mut message = Zeroizing::new(Vec::with_capacity(
            LENGTH_PREFIX_SIZE + MESSAGE_TYPE_SIZE + contents.len(),
        ));
        message.extend_from_slice(&length.to_be_bytes());
        message.push(message_type);
        message.extend_from_slice(contents);
        self.stream
            .write_all(&message)
            .and_then(|()| self.stream.flush())
            .map_err(CoreError::agent_send)
    }

    /// Reads one message.
    fn receive(&mut self) -> CoreResult<Vec<u8>> {
        let mut prefix = [0; LENGTH_PREFIX_SIZE];
        self.stream
            .read_exact(&mut prefix)
            .map_err(CoreError::agent_receive)?;
        let length = usize::try_from(u32::from_be_bytes(prefix))
            .map_err(|_| CoreError::reply_truncated())?;
        if length > MAX_REPLY_LENGTH {
            return Err(CoreError::reply_too_long(length));
        }
        let mut reply = vec![0; length];
        self.stream
            .read_exact(&mut reply)
            .map_err(CoreError::agent_receive)?;
        Ok(reply)
    }
}

/// Checks that `reply` is the agent's plain success message.
fn expect_success(reply: &[u8]) -> CoreResult<()> {
    match WireReader::new(reply).read_u8() {
        Some(SSH_AGENT_SUCCESS) => Ok(()),
        Some(SSH_AGENT_FAILURE) => Err(CoreError::agent_refused()),
        Some(other) => Err(CoreError::reply_unexpected(other)),
        None => Err(CoreError::reply_truncated()),
    }
}

/// `bytes` as an SSH `string`: a big-endian `uint32` length, then the bytes.
fn wire_string(bytes: &[u8]) -> CoreResult<Vec<u8>> {
    let length = u32::try_from(bytes.len()).map_err(|_| CoreError::request_too_long())?;
    let mut encoded = Vec::with_capacity(LENGTH_PREFIX_SIZE + bytes.len());
    encoded.extend_from_slice(&length.to_be_bytes());
    encoded.extend_from_slice(bytes);
    Ok(encoded)
}

/// Opens the agent's named pipe.
#[cfg(windows)]
fn open_named_pipe(endpoint: &Endpoint) -> CoreResult<AgentStream> {
    let Endpoint::NamedPipe(path) = endpoint else {
        return Err(CoreError::endpoint_unsupported(endpoint.clone()));
    };
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|source| CoreError::agent_connect(endpoint.clone(), source))
}

/// Named pipes exist only on Windows.
#[cfg(not(windows))]
fn open_named_pipe(endpoint: &Endpoint) -> CoreResult<AgentStream> {
    Err(CoreError::endpoint_unsupported(endpoint.clone()))
}

/// Connects to the agent's Unix socket.
#[cfg(unix)]
fn open_unix_socket(endpoint: &Endpoint) -> CoreResult<AgentStream> {
    let Endpoint::UnixSocket(path) = endpoint else {
        return Err(CoreError::endpoint_unsupported(endpoint.clone()));
    };
    std::os::unix::net::UnixStream::connect(path)
        .map_err(|source| CoreError::agent_connect(endpoint.clone(), source))
}

/// The standard library offers Unix sockets only on Unix.
#[cfg(not(unix))]
fn open_unix_socket(endpoint: &Endpoint) -> CoreResult<AgentStream> {
    Err(CoreError::endpoint_unsupported(endpoint.clone()))
}
