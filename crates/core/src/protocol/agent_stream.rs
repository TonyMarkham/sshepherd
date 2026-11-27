/// The connection to an agent on Windows: its named pipe, opened as a file.
#[cfg(windows)]
pub type AgentStream = std::fs::File;

/// The connection to an agent on Linux and macOS: its Unix domain socket.
#[cfg(unix)]
pub type AgentStream = std::os::unix::net::UnixStream;
