use crate::backend::windows_detection::{
    endpoint_for, is_native_pipe, msys_socket_port, program_kind, same_endpoint, ssh_endpoint,
};

use sshepherd_core::{AgentKind, Endpoint};

use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

/// The native agent's pipe. It must match `PIPE_PATH` in
/// `crates/platform/src/backend/windows_backend.rs`.
const NATIVE_PIPE: &str = r"\\.\pipe\openssh-ssh-agent";

/// The same pipe in other letters and slashes, which Windows treats as the
/// same pipe.
const NATIVE_PIPE_OTHER_SPELLING: &str = "//./PIPE/OpenSSH-SSH-Agent";

/// Another agent's pipe.
const OTHER_PIPE: &str = r"\\.\pipe\other-agent";

/// A Git for Windows agent socket file.
const MSYS_SOCKET: &str = r"C:\Users\me\AppData\Local\Temp\ssh-abc123\agent.42";

/// The folder every named pipe is listed in. It must match `PIPE_FOLDER` in
/// `crates/platform/src/backend/windows_detection.rs`.
const PIPE_FOLDER: &str = r"\\.\pipe\";

/// What an emulated Unix socket file holds: its marker, its port, then a
/// secret the client must send. The marker must match `MSYS_SOCKET_MAGIC` in
/// `crates/platform/src/backend/windows_detection.rs`.
const MSYS_SOCKET_CONTENTS: &str = "!<socket >49763 s 9B5F1B2C-11223344-55667788-99AABBCC";

/// The port in [`MSYS_SOCKET_CONTENTS`].
const MSYS_SOCKET_PORT: u16 = 49763;

/// The `IdentityAgent` value that turns the agent off. It must match
/// `IDENTITY_AGENT_NONE` in `crates/platform/src/backend/windows_detection.rs`.
const IDENTITY_AGENT_NONE: &str = "none";

/// The `IdentityAgent` value that defers to `SSH_AUTH_SOCK`. It must match
/// `AUTH_SOCK_VARIABLE` in `crates/platform/src/openssh/ssh_add.rs`.
const IDENTITY_AGENT_AUTH_SOCK: &str = "SSH_AUTH_SOCK";

/// The native agent's pipe as `IdentityAgent` names it. It must match
/// `IDENTITY_AGENT_PATH` in `crates/platform/src/backend/windows_backend.rs`.
const NATIVE_PIPE_FORWARD: &str = "//./pipe/openssh-ssh-agent";

/// The native agent's pipe in other letters.
const NATIVE_PIPE_UPPER: &str = r"\\.\PIPE\OpenSSH-SSH-Agent";

/// A Pageant pipe.
const PAGEANT_PIPE: &str = r"\\.\pipe\pageant.x";

/// A Unix socket file some other agent serves.
const OTHER_SOCKET: &str = r"C:\Users\x\agent.sock";

/// The native agent's program.
const SYSTEM_AGENT: &str = r"C:\Windows\System32\OpenSSH\ssh-agent.exe";

/// Git for Windows' agent program.
const GIT_AGENT: &str = r"C:\Program Files\Git\usr\bin\ssh-agent.exe";

/// 1Password's program.
const ONE_PASSWORD: &str = r"C:\Users\me\AppData\Local\1Password\app\8\1Password.exe";

/// A program no kind names.
const UNKNOWN_PROGRAM: &str = r"C:\Tools\KeeAgent.exe";

#[test]
fn given_no_settings_when_ssh_endpoint_then_native_pipe() {
    // given
    let identity_agent = None;
    let auth_sock = None;

    // when
    let endpoint = ssh_endpoint(identity_agent, auth_sock);

    // then
    assert_eq!(
        endpoint,
        Some(Endpoint::NamedPipe(PathBuf::from(NATIVE_PIPE)))
    );
}

#[test]
fn given_auth_sock_socket_when_ssh_endpoint_then_that_socket() {
    // given
    let auth_sock = Some(OsString::from(MSYS_SOCKET));

    // when
    let endpoint = ssh_endpoint(None, auth_sock);

    // then
    assert_eq!(
        endpoint,
        Some(Endpoint::UnixSocket(PathBuf::from(MSYS_SOCKET)))
    );
}

#[test]
fn given_identity_agent_pipe_when_ssh_endpoint_then_it_beats_auth_sock() {
    // given
    let identity_agent = Some(OTHER_PIPE);
    let auth_sock = Some(OsString::from(MSYS_SOCKET));

    // when
    let endpoint = ssh_endpoint(identity_agent, auth_sock);

    // then
    assert_eq!(
        endpoint,
        Some(Endpoint::NamedPipe(PathBuf::from(OTHER_PIPE)))
    );
}

#[test]
fn given_identity_agent_auth_sock_when_ssh_endpoint_then_auth_sock() {
    // given
    let identity_agent = Some(IDENTITY_AGENT_AUTH_SOCK);
    let auth_sock = Some(OsString::from(OTHER_PIPE));

    // when
    let endpoint = ssh_endpoint(identity_agent, auth_sock);

    // then
    assert_eq!(
        endpoint,
        Some(Endpoint::NamedPipe(PathBuf::from(OTHER_PIPE)))
    );
}

#[test]
fn given_identity_agent_none_when_ssh_endpoint_then_none() {
    // given
    let identity_agent = Some(IDENTITY_AGENT_NONE);

    // when
    let endpoint = ssh_endpoint(identity_agent, None);

    // then
    assert_eq!(endpoint, None);
}

#[test]
fn given_pipe_path_with_forward_slashes_when_endpoint_for_then_named_pipe() {
    // given
    let path = PathBuf::from(NATIVE_PIPE_OTHER_SPELLING);

    // when
    let endpoint = endpoint_for(path.clone());

    // then
    assert_eq!(endpoint, Endpoint::NamedPipe(path));
}

#[test]
fn given_pipe_in_other_spelling_when_compared_then_same_endpoint() {
    // given
    let first = Endpoint::NamedPipe(PathBuf::from(NATIVE_PIPE));
    let second = Endpoint::NamedPipe(PathBuf::from(NATIVE_PIPE_OTHER_SPELLING));

    // when
    let same = same_endpoint(&first, &second);

    // then
    assert!(same);
}

#[test]
fn given_different_pipes_when_compared_then_not_same_endpoint() {
    // given
    let first = Endpoint::NamedPipe(PathBuf::from(NATIVE_PIPE));
    let second = Endpoint::NamedPipe(PathBuf::from(OTHER_PIPE));

    // when
    let same = same_endpoint(&first, &second);

    // then
    assert!(!same);
}

#[test]
fn given_msys_socket_contents_when_parsed_then_port() {
    // given
    let contents = MSYS_SOCKET_CONTENTS;

    // when
    let port = msys_socket_port(contents);

    // then
    assert_eq!(port, Some(MSYS_SOCKET_PORT));
}

#[test]
fn given_other_file_contents_when_parsed_then_no_port() {
    // given
    let contents = NATIVE_PIPE;

    // when
    let port = msys_socket_port(contents);

    // then
    assert_eq!(port, None);
}

#[test]
fn given_programs_when_kind_read_then_each_named() {
    // given
    let system_agent = PathBuf::from(SYSTEM_AGENT);

    // when
    let kinds = [SYSTEM_AGENT, GIT_AGENT, ONE_PASSWORD, UNKNOWN_PROGRAM]
        .map(|image| program_kind(&PathBuf::from(image), &system_agent));

    // then
    assert_eq!(
        kinds,
        [
            AgentKind::Native,
            AgentKind::GitForWindows,
            AgentKind::OnePassword,
            AgentKind::Other
        ]
    );
}

#[test]
fn given_windows_when_pipe_folder_listed_then_it_can_be_read() {
    // given
    let folder = PIPE_FOLDER;

    // when
    let listing = fs::read_dir(folder);

    // then
    assert!(listing.is_ok());
}

#[test]
fn given_native_pipe_in_any_spelling_when_checked_then_native() {
    // given
    let paths = [NATIVE_PIPE, NATIVE_PIPE_FORWARD, NATIVE_PIPE_UPPER];

    // when
    let native = paths.map(|path| is_native_pipe(Path::new(path)));

    // then
    assert_eq!(native, [true, true, true]);
}

#[test]
fn given_other_agents_when_checked_then_not_native() {
    // given
    let paths = [PAGEANT_PIPE, OTHER_SOCKET];

    // when
    let native = paths.map(|path| is_native_pipe(Path::new(path)));

    // then
    assert_eq!(native, [false, false]);
}
