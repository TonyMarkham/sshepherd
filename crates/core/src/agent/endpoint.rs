use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    path::{Path, PathBuf},
};

/// Where SSH clients connect to an agent.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Endpoint {
    /// A Unix domain socket. Linux and macOS use these, and clients find
    /// them through the `SSH_AUTH_SOCK` environment variable.
    UnixSocket(PathBuf),
    /// A Windows named pipe, such as `\\.\pipe\openssh-ssh-agent`.
    NamedPipe(PathBuf),
}

impl Endpoint {
    /// The socket's or pipe's path, the value `SSH_AUTH_SOCK` takes to name
    /// this agent.
    #[must_use]
    pub fn path(&self) -> &Path {
        match self {
            Self::UnixSocket(path) | Self::NamedPipe(path) => path,
        }
    }
}

impl Display for Endpoint {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::UnixSocket(path) | Self::NamedPipe(path) => {
                write!(formatter, "{}", path.display())
            }
        }
    }
}
