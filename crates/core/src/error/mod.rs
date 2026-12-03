mod result;

// ---------------------------------------------------------------------------------------------- //

pub use crate::error::result::Result;

// ---------------------------------------------------------------------------------------------- //

use crate::Endpoint;

use error_location::ErrorLocation;
use std::{io, panic::Location, path::PathBuf};

/// Every error this crate reports.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The agent could not be reached at its endpoint.
    #[error("failed to connect to the SSH agent at {endpoint}: {source} {location}")]
    AgentConnect {
        /// Where the agent was looked for.
        endpoint: Endpoint,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from connecting.
        #[source]
        source: io::Error,
    },

    /// The endpoint is a kind this platform cannot connect to.
    #[error("sshepherd cannot connect to {endpoint} on this platform {location}")]
    EndpointUnsupported {
        /// The endpoint that cannot be reached.
        endpoint: Endpoint,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// A request is too long for the agent protocol's length field.
    #[error("the request is too long to send to the SSH agent {location}")]
    RequestTooLong {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// A request could not be sent to the agent.
    #[error("failed to send a request to the SSH agent: {source} {location}")]
    AgentSend {
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from writing.
        #[source]
        source: io::Error,
    },

    /// The agent's reply could not be read.
    #[error("failed to read the SSH agent's reply: {source} {location}")]
    AgentReceive {
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from reading.
        #[source]
        source: io::Error,
    },

    /// The agent answered that it could not carry out the request.
    #[error("the SSH agent refused the request {location}")]
    AgentRefused {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The agent's reply announced a length over the limit sshepherd
    /// accepts.
    #[error("the SSH agent's reply of {length} bytes is longer than sshepherd accepts {location}")]
    ReplyTooLong {
        /// The length the reply announced.
        length: usize,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The agent replied with a message that does not answer the request.
    #[error("the SSH agent replied with unexpected message type {message_type} {location}")]
    ReplyUnexpected {
        /// The message type the agent sent.
        message_type: u8,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The agent's reply ended before the data it announced.
    #[error("the SSH agent's reply was cut short or malformed {location}")]
    ReplyTruncated {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The folder holding key files could not be listed.
    #[error("failed to list the key folder {}: {source} {location}", .path.display())]
    KeyDirectoryRead {
        /// The folder that failed to list.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from listing it.
        #[source]
        source: io::Error,
    },

    /// A public key file could not be read.
    #[error("failed to read the public key file {}: {source} {location}", .path.display())]
    KeyFileRead {
        /// The file that failed to read.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from reading it.
        #[source]
        source: io::Error,
    },

    /// Text that should be a key fingerprint is not one.
    #[error("{text:?} is not a SHA256 key fingerprint {location}")]
    FingerprintMalformed {
        /// The text that was given.
        text: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// A `.pub` file does not hold a public key in OpenSSH's one-line format.
    #[error("skipped {}: it is not an OpenSSH public key file {location}", .path.display())]
    KeyFileMalformed {
        /// The file that could not be parsed.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// Text holds the start marker of sshepherd's managed block, but no end
    /// marker after it, so where the block ends is unknown.
    #[error("the sshepherd block has no end marker {location}")]
    ManagedBlockUnterminated {
        /// Where the error was raised.
        location: ErrorLocation,
    },
}

impl Error {
    /// Builds [`Error::AgentConnect`], recording the caller's location.
    #[track_caller]
    pub(crate) fn agent_connect(endpoint: Endpoint, source: io::Error) -> Self {
        Self::AgentConnect {
            endpoint,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::EndpointUnsupported`], recording the caller's location.
    #[track_caller]
    pub(crate) fn endpoint_unsupported(endpoint: Endpoint) -> Self {
        Self::EndpointUnsupported {
            endpoint,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::RequestTooLong`], recording the caller's location.
    #[track_caller]
    pub(crate) fn request_too_long() -> Self {
        Self::RequestTooLong {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::AgentSend`], recording the caller's location.
    #[track_caller]
    pub(crate) fn agent_send(source: io::Error) -> Self {
        Self::AgentSend {
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::AgentReceive`], recording the caller's location.
    #[track_caller]
    pub(crate) fn agent_receive(source: io::Error) -> Self {
        Self::AgentReceive {
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::AgentRefused`], recording the caller's location.
    #[track_caller]
    pub(crate) fn agent_refused() -> Self {
        Self::AgentRefused {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ReplyTooLong`], recording the caller's location.
    #[track_caller]
    pub(crate) fn reply_too_long(length: usize) -> Self {
        Self::ReplyTooLong {
            length,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ReplyUnexpected`], recording the caller's location.
    #[track_caller]
    pub(crate) fn reply_unexpected(message_type: u8) -> Self {
        Self::ReplyUnexpected {
            message_type,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ReplyTruncated`], recording the caller's location.
    #[track_caller]
    pub(crate) fn reply_truncated() -> Self {
        Self::ReplyTruncated {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::KeyDirectoryRead`], recording the caller's location.
    #[track_caller]
    pub(crate) fn key_directory_read(path: PathBuf, source: io::Error) -> Self {
        Self::KeyDirectoryRead {
            path,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::KeyFileRead`], recording the caller's location.
    #[track_caller]
    pub(crate) fn key_file_read(path: PathBuf, source: io::Error) -> Self {
        Self::KeyFileRead {
            path,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::FingerprintMalformed`], recording the caller's location.
    #[track_caller]
    pub(crate) fn fingerprint_malformed(text: String) -> Self {
        Self::FingerprintMalformed {
            text,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::KeyFileMalformed`], recording the caller's location.
    #[track_caller]
    pub(crate) fn key_file_malformed(path: PathBuf) -> Self {
        Self::KeyFileMalformed {
            path,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ManagedBlockUnterminated`], recording the caller's
    /// location.
    #[track_caller]
    pub(crate) fn managed_block_unterminated() -> Self {
        Self::ManagedBlockUnterminated {
            location: ErrorLocation::from(Location::caller()),
        }
    }
}
