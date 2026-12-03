//! Finding every SSH agent on a Windows machine, and which one `ssh` uses.
//!
//! Several agents can serve SSH clients on Windows. The native service, and
//! the agents in 1Password and Bitwarden, all serve the same named pipe, so
//! the program serving it is named by the pipe's server process. Pageant
//! serves a pipe of its own, and Git for Windows' `ssh-agent` serves an
//! emulated Unix socket: a small file that names a port on this machine.

use crate::{
    backend::windows_backend::{PIPE_PATH, service_process_id},
    openssh::{ssh_add::AUTH_SOCK_VARIABLE, system_program::SystemProgram},
};

use sshepherd_core::{AgentKind, DetectedAgent, Endpoint};

use std::{
    env,
    ffi::OsString,
    fs::{self, OpenOptions},
    io::ErrorKind,
    net::{Ipv4Addr, SocketAddr, TcpStream},
    os::windows::{
        ffi::OsStringExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::FALSE,
    System::{
        Pipes::GetNamedPipeServerProcessId,
        Threading::{
            OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
            QueryFullProcessImageNameW,
        },
    },
};

/// The folder every named pipe on this machine is listed in.
const PIPE_FOLDER: &str = r"\\.\pipe\";

/// The same folder written with forward slashes, which Windows also accepts
/// in a pipe's path.
const PIPE_FOLDER_FORWARD: &str = "//./pipe/";

/// How Pageant's pipe names start. Since PuTTY 0.75 it serves a pipe whose
/// name goes on with the user's name and a hash, so the full name is never
/// fixed.
const PAGEANT_PIPE_PREFIX: &str = "pageant.";

/// How the folders holding Git for Windows' agent sockets are named, inside
/// the temporary folder that Git maps `/tmp` to.
const MSYS_SOCKET_FOLDER_PREFIX: &str = "ssh-";

/// How Git for Windows' agent socket files are named inside those folders.
const MSYS_SOCKET_FILE_PREFIX: &str = "agent.";

/// How an emulated Unix socket file starts, before the port it names. The
/// MSYS and Cygwin runtimes, which Git for Windows uses, write it this way.
const MSYS_SOCKET_MAGIC: &str = "!<socket >";

/// How long to wait for an emulated socket's port to accept a connection.
const MSYS_CONNECT_TIMEOUT: Duration = Duration::from_millis(500);

/// The name of OpenSSH's client.
const SSH_PROGRAM: &str = "ssh";

/// The name of the native agent's program.
const SSH_AGENT_PROGRAM: &str = "ssh-agent";

/// The `ssh` option that prints its settings for a host and connects to
/// nothing.
const DUMP_CONFIG_OPTION: &str = "-G";

/// The host `ssh -G` is asked about. The `.invalid` top-level name is
/// reserved, so no real host's settings match it, only those for every host.
const PLACEHOLDER_HOST: &str = "sshepherd.invalid";

/// How `ssh -G` starts the line holding its `IdentityAgent` setting.
const IDENTITY_AGENT_PREFIX: &str = "identityagent ";

/// The `IdentityAgent` value that turns the agent off.
const IDENTITY_AGENT_NONE: &str = "none";

/// How an `IdentityAgent` value that names an environment variable starts.
const ENVIRONMENT_PREFIX: char = '$';

/// How an `IdentityAgent` value inside the home folder starts.
const HOME_PREFIX: &str = "~";

/// The separator Windows paths are compared with.
const BACKSLASH: char = '\\';

/// The other separator Windows accepts in a path.
const FORWARD_SLASH: char = '/';

/// 1Password's program, in lower case.
const ONE_PASSWORD_EXE: &str = "1password.exe";

/// Bitwarden's program, in lower case.
const BITWARDEN_EXE: &str = "bitwarden.exe";

/// Pageant's program, in lower case.
const PAGEANT_EXE: &str = "pageant.exe";

/// The file name of an `ssh-agent` program, in lower case.
const SSH_AGENT_EXE: &str = "ssh-agent.exe";

/// A folder name, in lower case, that marks a program as Git for Windows'
/// own, such as `C:\Program Files\Git\usr\bin\ssh-agent.exe`.
const GIT_FOLDER: &str = "git";

/// The most UTF-16 units a program's full path can take, which is the
/// longest path Windows allows.
const IMAGE_PATH_CAPACITY: usize = 32_768;

/// Every SSH agent found on this machine, each marked with whether `ssh`
/// uses it. Nothing found is changed, stopped or taken over.
pub(crate) fn detect() -> Vec<DetectedAgent> {
    let native_process = service_process_id();
    let ssh_endpoint = ssh_endpoint(identity_agent().as_deref(), env::var_os(AUTH_SOCK_VARIABLE));
    let mut agents = Vec::new();
    agents.extend(pipe_agent(Path::new(PIPE_PATH), native_process));
    agents.extend(pageant_agents());
    agents.extend(msys_agents());
    if let Some(endpoint) = &ssh_endpoint
        && !agents
            .iter()
            .any(|agent: &DetectedAgent| same_endpoint(&agent.endpoint, endpoint))
    {
        agents.extend(endpoint_agent(endpoint, native_process));
    }
    agents
        .into_iter()
        .map(|agent| {
            let used = ssh_endpoint
                .as_ref()
                .is_some_and(|endpoint| same_endpoint(&agent.endpoint, endpoint));
            agent.with_used_by_ssh(used)
        })
        .collect()
}

/// Where `ssh` looks for its agent, or `None` when its settings turn the
/// agent off.
///
/// An `IdentityAgent` setting, `identity_agent`, comes first. Without one,
/// or when it names `SSH_AUTH_SOCK`, the variable's value `auth_sock` is
/// used, and without that the native agent's fixed pipe.
pub(crate) fn ssh_endpoint(
    identity_agent: Option<&str>,
    auth_sock: Option<OsString>,
) -> Option<Endpoint> {
    match identity_agent {
        Some(value) if value.eq_ignore_ascii_case(IDENTITY_AGENT_NONE) => None,
        Some(value) if value != AUTH_SOCK_VARIABLE => Some(endpoint_for(expand(value))),
        _ => Some(auth_sock.filter(|value| !value.is_empty()).map_or_else(
            || Endpoint::NamedPipe(PathBuf::from(PIPE_PATH)),
            |value| endpoint_for(PathBuf::from(value)),
        )),
    }
}

/// `path` as an endpoint: a named pipe when it is in the pipe folder, and
/// otherwise an emulated Unix socket file.
pub(crate) fn endpoint_for(path: PathBuf) -> Endpoint {
    let lower = path.to_string_lossy().to_lowercase();
    if lower.starts_with(PIPE_FOLDER) || lower.starts_with(PIPE_FOLDER_FORWARD) {
        Endpoint::NamedPipe(path)
    } else {
        Endpoint::UnixSocket(path)
    }
}

/// Whether `path` is the native agent's pipe, `\\.\pipe\openssh-ssh-agent`,
/// however it is written: in any case, and with either slash.
#[must_use]
pub fn is_native_pipe(path: &Path) -> bool {
    same_endpoint(
        &endpoint_for(path.to_path_buf()),
        &Endpoint::NamedPipe(PathBuf::from(PIPE_PATH)),
    )
}

/// Whether `first` and `second` are the same endpoint. Windows paths ignore
/// case, and take either slash.
pub(crate) fn same_endpoint(first: &Endpoint, second: &Endpoint) -> bool {
    let normal = |endpoint: &Endpoint| {
        endpoint
            .path()
            .to_string_lossy()
            .to_lowercase()
            .replace(FORWARD_SLASH, BACKSLASH.encode_utf8(&mut [0; 4]))
    };
    matches!(
        (first, second),
        (Endpoint::NamedPipe(_), Endpoint::NamedPipe(_))
            | (Endpoint::UnixSocket(_), Endpoint::UnixSocket(_))
    ) && normal(first) == normal(second)
}

/// The port an emulated Unix socket file's `contents` name, or `None` when
/// they are not an emulated socket's.
pub(crate) fn msys_socket_port(contents: &str) -> Option<u16> {
    contents
        .strip_prefix(MSYS_SOCKET_MAGIC)?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

/// Which kind of agent the program at `image` is. `system_agent` is the
/// native agent's program, which serves the native service.
pub(crate) fn program_kind(image: &Path, system_agent: &Path) -> AgentKind {
    let name = image
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match name.as_str() {
        ONE_PASSWORD_EXE => AgentKind::OnePassword,
        BITWARDEN_EXE => AgentKind::Bitwarden,
        PAGEANT_EXE => AgentKind::Pageant,
        SSH_AGENT_EXE if same_path(image, system_agent) => AgentKind::Native,
        SSH_AGENT_EXE if has_git_folder(image) => AgentKind::GitForWindows,
        _ => AgentKind::Other,
    }
}

/// The value of `ssh`'s `IdentityAgent` setting, as `ssh -G` prints it, or
/// `None` when it has none or `ssh` cannot be run.
pub(crate) fn identity_agent() -> Option<String> {
    let program = SystemProgram::locate(SSH_PROGRAM).ok()?;
    let output = program
        .command()
        .arg(DUMP_CONFIG_OPTION)
        .arg(PLACEHOLDER_HOST)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| line.strip_prefix(IDENTITY_AGENT_PREFIX))
        .map(|value| value.trim().to_owned())
}

/// An `IdentityAgent` value as a path: a `$` names an environment variable,
/// and a leading `~` the home folder.
fn expand(value: &str) -> PathBuf {
    if let Some(variable) = value.strip_prefix(ENVIRONMENT_PREFIX) {
        return env::var_os(variable).map(PathBuf::from).unwrap_or_default();
    }
    if let Some(rest) = value.strip_prefix(HOME_PREFIX)
        && let Some(home) = env::home_dir()
    {
        return home.join(rest.trim_start_matches([FORWARD_SLASH, BACKSLASH]));
    }
    PathBuf::from(value)
}

/// The agent at `endpoint`, if there is one.
fn endpoint_agent(endpoint: &Endpoint, native_process: Option<u32>) -> Option<DetectedAgent> {
    match endpoint {
        Endpoint::NamedPipe(path) => pipe_agent(path, native_process),
        Endpoint::UnixSocket(path) => msys_socket_agent(path),
        // `Endpoint` may gain kinds, and no other kind is known on Windows.
        _ => None,
    }
}

/// The agent serving the pipe at `path`, or `None` when no pipe is there.
/// `native_process` is the native service's process, when it is running.
fn pipe_agent(path: &Path, native_process: Option<u32>) -> Option<DetectedAgent> {
    let endpoint = Endpoint::NamedPipe(path.to_path_buf());
    let (server, answers) = match OpenOptions::new().read(true).write(true).open(path) {
        Ok(pipe) => (server_process_id(&pipe), true),
        Err(source) if source.kind() == ErrorKind::NotFound => return None,
        // The pipe is there, but busy or refused.
        Err(_) => (None, false),
    };
    let (kind, program) = classify(server, native_process);
    Some(DetectedAgent::new(kind, endpoint, answers).with_program(program))
}

/// Which kind of agent the process `server` is, and its program's file name
/// when no kind names it.
///
/// A server that cannot be named is taken to be the native service while
/// that service is running, since it is the usual server.
fn classify(server: Option<u32>, native_process: Option<u32>) -> (AgentKind, Option<String>) {
    let Some(server) = server else {
        return if native_process.is_some() {
            (AgentKind::Native, None)
        } else {
            (AgentKind::Other, None)
        };
    };
    if Some(server) == native_process {
        return (AgentKind::Native, None);
    }
    let Some(image) = process_image(server) else {
        return (AgentKind::Other, None);
    };
    let system_agent = SystemProgram::locate(SSH_AGENT_PROGRAM)
        .map(|program| program.path().to_path_buf())
        .unwrap_or_default();
    let kind = program_kind(&image, &system_agent);
    let program = (kind == AgentKind::Other)
        .then(|| {
            image
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .flatten();
    (kind, program)
}

/// Every Pageant pipe on this machine.
fn pageant_agents() -> Vec<DetectedAgent> {
    let Ok(pipes) = fs::read_dir(PIPE_FOLDER) else {
        return Vec::new();
    };
    pipes
        .flatten()
        .filter(|pipe| {
            pipe.file_name()
                .to_string_lossy()
                .starts_with(PAGEANT_PIPE_PREFIX)
        })
        .map(|pipe| {
            let path = Path::new(PIPE_FOLDER).join(pipe.file_name());
            DetectedAgent::new(AgentKind::Pageant, Endpoint::NamedPipe(path), true)
        })
        .collect()
}

/// Every Git for Windows agent socket in the temporary folder whose agent
/// answers. Sockets whose agent has gone are left out, because the files
/// outlive it.
fn msys_agents() -> Vec<DetectedAgent> {
    let Ok(folders) = fs::read_dir(env::temp_dir()) else {
        return Vec::new();
    };
    folders
        .flatten()
        .filter(|folder| {
            folder
                .file_name()
                .to_string_lossy()
                .starts_with(MSYS_SOCKET_FOLDER_PREFIX)
        })
        .filter_map(|folder| fs::read_dir(folder.path()).ok())
        .flat_map(|files| files.flatten())
        .filter(|file| {
            file.file_name()
                .to_string_lossy()
                .starts_with(MSYS_SOCKET_FILE_PREFIX)
        })
        .filter_map(|file| msys_socket_agent(&file.path()))
        .filter(|agent| agent.answers)
        .collect()
}

/// The Git for Windows agent whose emulated socket file is at `path`, or
/// `None` when the file is missing or is not a socket file.
fn msys_socket_agent(path: &Path) -> Option<DetectedAgent> {
    let contents = fs::read_to_string(path).ok()?;
    let port = msys_socket_port(&contents)?;
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let answers = TcpStream::connect_timeout(&address, MSYS_CONNECT_TIMEOUT).is_ok();
    Some(DetectedAgent::new(
        AgentKind::GitForWindows,
        Endpoint::UnixSocket(path.to_path_buf()),
        answers,
    ))
}

/// The process serving `pipe`, or `None` when Windows does not say.
fn server_process_id(pipe: &fs::File) -> Option<u32> {
    let mut process = 0;
    // SAFETY: `pipe` keeps its handle open for the whole call, and `process`
    // is a `u32` that outlives it.
    let found = unsafe { GetNamedPipeServerProcessId(pipe.as_raw_handle(), &raw mut process) };
    (found != FALSE).then_some(process)
}

/// The full path of process `process`'s program, or `None` when this user
/// may not read it.
fn process_image(process: u32) -> Option<PathBuf> {
    // SAFETY: `OpenProcess` takes only plain values, and returns a null
    // handle when it fails.
    let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, process) };
    if raw.is_null() {
        return None;
    }
    // SAFETY: `raw` was just opened, and nothing else owns it, so the
    // `OwnedHandle` may close it.
    let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
    let mut buffer = vec![0_u16; IMAGE_PATH_CAPACITY];
    let mut length = u32::try_from(buffer.len()).ok()?;
    // SAFETY: `handle` is open, `buffer` holds `length` units, and Windows
    // writes no more than that, then sets `length` to what it wrote.
    let read = unsafe {
        QueryFullProcessImageNameW(
            handle.as_raw_handle(),
            PROCESS_NAME_WIN32,
            buffer.as_mut_ptr(),
            &raw mut length,
        )
    };
    if read == FALSE {
        return None;
    }
    let length = usize::try_from(length).ok()?;
    Some(PathBuf::from(OsString::from_wide(buffer.get(..length)?)))
}

/// Whether `first` and `second` are the same file's path, ignoring case.
fn same_path(first: &Path, second: &Path) -> bool {
    first.to_string_lossy().to_lowercase() == second.to_string_lossy().to_lowercase()
}

/// Whether one of `image`'s folders is named `Git`.
fn has_git_folder(image: &Path) -> bool {
    image
        .parent()
        .into_iter()
        .flat_map(Path::components)
        .any(|component| component.as_os_str().to_string_lossy().to_lowercase() == GIT_FOLDER)
}
