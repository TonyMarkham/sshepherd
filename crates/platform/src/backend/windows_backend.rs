use crate::{
    backend::{
        windows_detection::{detect, identity_agent, is_native_pipe, ssh_endpoint},
        windows_setup::{
            canonical_account, current_account, dacl_allows_stop, full_sid, service_dacl,
            set_service_dacl, with_stop_ace,
        },
    },
    error::{Error as PlatformError, Result as PlatformResult},
    openssh::ssh_add::AUTH_SOCK_VARIABLE,
    operation::Operation,
};

use sshepherd_core::{
    AgentBackend, AgentState, AgentStatus, DetectedAgent, Endpoint, SetupChange, SetupChangeKind,
    StartupType,
};

use std::{
    env,
    ffi::OsStr,
    fs::OpenOptions,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    ptr, thread,
    time::{Duration, Instant},
};
use windows_service::{
    Error as ServiceError,
    service::{Service, ServiceAccess, ServiceStartType, ServiceState, ServiceStatus},
    service_manager::{ServiceManager, ServiceManagerAccess},
};
use windows_sys::Win32::{
    Foundation::{
        ERROR_ACCESS_DENIED, ERROR_SERVICE_ALREADY_RUNNING, ERROR_SERVICE_DISABLED,
        ERROR_SERVICE_DOES_NOT_EXIST, ERROR_SERVICE_NOT_ACTIVE, FALSE,
    },
    System::Services::{ChangeServiceConfigW, SERVICE_NO_CHANGE},
};

/// The name Windows knows the Win32-OpenSSH agent service by, as
/// `sc.exe query ssh-agent` shows it. Its display name is "OpenSSH
/// Authentication Agent".
pub(crate) const SERVICE_NAME: &str = "ssh-agent";

/// The named pipe the Win32-OpenSSH agent serves. The name is fixed by
/// Win32-OpenSSH, and its `ssh` and `ssh-add` connect to it when
/// `SSH_AUTH_SOCK` is not set.
pub(crate) const PIPE_PATH: &str = r"\\.\pipe\openssh-ssh-agent";

/// The native agent's pipe as `sshepherd config` writes it in an
/// `IdentityAgent` line. `ssh_config` reads a backslash as an escape, so a
/// backslash path loses its first backslash there; forward slashes survive,
/// and the agent answers on them.
pub const IDENTITY_AGENT_PATH: &str = "//./pipe/openssh-ssh-agent";

/// How to install the agent's service, in the words `PLAN_win.md` gives.
/// The service comes with the OpenSSH Client optional feature, so a missing
/// agent is fixed by adding that feature.
pub const INSTALL_HINT: &str =
    "add the OpenSSH Client optional feature in Settings, under System, then Optional features";

/// While a service is starting or stopping, it is polled every
/// `wait_hint / POLL_DIVISOR`, kept between [`MIN_POLL_INTERVAL`] and
/// [`MAX_POLL_INTERVAL`]. All three values come from Microsoft's "Starting a
/// Service" sample in the Win32 services documentation.
const POLL_DIVISOR: u32 = 10;

/// The shortest wait between two polls of a starting or stopping service.
/// See [`POLL_DIVISOR`].
const MIN_POLL_INTERVAL: Duration = Duration::from_secs(1);

/// The longest wait between two polls of a starting or stopping service.
/// See [`POLL_DIVISOR`].
const MAX_POLL_INTERVAL: Duration = Duration::from_secs(10);

/// How often `start` tries the agent's pipe again while the service reports
/// running but the pipe is not there yet.
const PIPE_POLL_INTERVAL: Duration = Duration::from_millis(100);

/// How long `start` waits for the agent's pipe after the service reports
/// running, before it reports that the start stalled.
const PIPE_WAIT_LIMIT: Duration = Duration::from_secs(5);

/// Manages the Windows "OpenSSH Authentication Agent" service, which serves
/// the named pipe `\\.\pipe\openssh-ssh-agent`.
#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsBackend;

impl AgentBackend for WindowsBackend {
    type Error = PlatformError;

    fn detect(&self) -> Vec<DetectedAgent> {
        detect()
    }

    fn status(&self) -> PlatformResult<AgentStatus> {
        let access = ServiceAccess::QUERY_STATUS | ServiceAccess::QUERY_CONFIG;
        let Some(service) = open_service(access, Operation::Status)? else {
            return Ok(AgentStatus::NotInstalled);
        };
        let state = query_status(&service)?.current_state;
        let start_type = query_start_type(&service)?;
        Ok(AgentStatus::Installed {
            state: agent_state(state),
            startup: startup_type(start_type),
        })
    }

    fn start(&self) -> PlatformResult<Endpoint> {
        let access = ServiceAccess::START | ServiceAccess::QUERY_STATUS;
        let service = open_installed_service(access, Operation::Start)?;
        if let Err(source) = service.start::<&OsStr>(&[]) {
            match win32_code(&source) {
                Some(ERROR_SERVICE_ALREADY_RUNNING) => {}
                Some(ERROR_SERVICE_DISABLED) => {
                    return Err(PlatformError::service_disabled(SERVICE_NAME));
                }
                Some(ERROR_ACCESS_DENIED) => {
                    return Err(PlatformError::access_denied(Operation::Start, SERVICE_NAME));
                }
                _ => return Err(PlatformError::service_start(SERVICE_NAME, into_io(source))),
            }
        }
        let status = wait_while_pending(&service, ServiceState::StartPending)?;
        if status.current_state == ServiceState::Running
            && wait_for_pipe(Path::new(PIPE_PATH), PIPE_WAIT_LIMIT)
        {
            Ok(endpoint())
        } else {
            Err(PlatformError::service_stalled(
                Operation::Start,
                SERVICE_NAME,
            ))
        }
    }

    fn stop(&self) -> PlatformResult<()> {
        let access = ServiceAccess::STOP | ServiceAccess::QUERY_STATUS;
        let service = open_installed_service(access, Operation::Stop)?;
        if let Err(source) = service.stop() {
            match win32_code(&source) {
                Some(ERROR_SERVICE_NOT_ACTIVE) => {}
                Some(ERROR_ACCESS_DENIED) => {
                    return Err(PlatformError::access_denied(Operation::Stop, SERVICE_NAME));
                }
                _ => return Err(PlatformError::service_stop(SERVICE_NAME, into_io(source))),
            }
        }
        let status = wait_while_pending(&service, ServiceState::StopPending)?;
        if status.current_state == ServiceState::Stopped {
            Ok(())
        } else {
            Err(PlatformError::service_stalled(
                Operation::Stop,
                SERVICE_NAME,
            ))
        }
    }

    fn enable(&self) -> PlatformResult<()> {
        let access = ServiceAccess::QUERY_CONFIG | ServiceAccess::CHANGE_CONFIG;
        let service = open_installed_service(access, Operation::Enable)?;
        // An enabled service keeps its startup type, so enabling never turns
        // autostart off.
        if query_start_type(&service)? == ServiceStartType::Disabled {
            change_start_type(&service, ServiceStartType::OnDemand, Operation::Enable)?;
        }
        Ok(())
    }

    fn disable(&self) -> PlatformResult<()> {
        let service = open_installed_service(ServiceAccess::CHANGE_CONFIG, Operation::Disable)?;
        change_start_type(&service, ServiceStartType::Disabled, Operation::Disable)
    }

    fn set_autostart(&self, enabled: bool) -> PlatformResult<()> {
        let access = ServiceAccess::QUERY_CONFIG | ServiceAccess::CHANGE_CONFIG;
        let service = open_installed_service(access, Operation::SetAutostart)?;
        // Autostart only chooses between Automatic and Manual. Enabling a
        // disabled service is `enable`'s job, so it is never done as a side
        // effect here.
        if query_start_type(&service)? == ServiceStartType::Disabled {
            return Err(PlatformError::service_disabled(SERVICE_NAME));
        }
        let start_type = if enabled {
            ServiceStartType::AutoStart
        } else {
            ServiceStartType::OnDemand
        };
        change_start_type(&service, start_type, Operation::SetAutostart)
    }

    fn ssh_finds_agent(&self) -> PlatformResult<bool> {
        let endpoint = ssh_endpoint(identity_agent().as_deref(), env::var_os(AUTH_SOCK_VARIABLE));
        Ok(endpoint.is_some_and(|endpoint| is_native_pipe(endpoint.path())))
    }

    fn setup_changes(&self, account: Option<&str>) -> PlatformResult<Vec<SetupChange>> {
        let account = match account {
            Some(account) => canonical_account(account)?,
            None => current_account()?,
        };
        let access = ServiceAccess::QUERY_CONFIG | ServiceAccess::READ_CONTROL;
        let service = open_installed_service(access, Operation::Setup)?;
        let start_type = query_start_type(&service)?;
        let dacl = service_dacl(&service)?;
        Ok(setup_changes_for(start_type, &dacl, account, full_sid))
    }

    fn make_setup_change(&self, change: &SetupChangeKind) -> PlatformResult<()> {
        match change {
            SetupChangeKind::EnableAgent => self.enable(),
            SetupChangeKind::StartAtBoot => self.set_autostart(true),
            SetupChangeKind::AllowStop { account } => allow_stop(account),
            _ => Err(PlatformError::not_implemented(Operation::Setup)),
        }
    }
}

/// `setup`'s three changes for `account`, in the order they are made, each
/// in place as the service's `start_type` and `dacl` say: enabling when it
/// isn't disabled, starting at boot when it starts automatically, and
/// letting `account` stop it when [`dacl_allows_stop`] says so. `full_sid`
/// is passed on to [`dacl_allows_stop`].
pub(crate) fn setup_changes_for(
    start_type: ServiceStartType,
    dacl: &str,
    account: String,
    full_sid: impl Fn(&str) -> Option<String>,
) -> Vec<SetupChange> {
    let allows_stop = dacl_allows_stop(dacl, &account, full_sid);
    vec![
        SetupChange::new(
            SetupChangeKind::EnableAgent,
            start_type != ServiceStartType::Disabled,
        ),
        SetupChange::new(
            SetupChangeKind::StartAtBoot,
            start_type == ServiceStartType::AutoStart,
        ),
        SetupChange::new(SetupChangeKind::AllowStop { account }, allows_stop),
    ]
}

/// Adds an ACE to the agent service's DACL that lets `account` stop it,
/// unless the DACL already does.
fn allow_stop(account: &str) -> PlatformResult<()> {
    let account = canonical_account(account)?;
    let access = ServiceAccess::READ_CONTROL | ServiceAccess::WRITE_DAC;
    let service = open_installed_service(access, Operation::Setup)?;
    let dacl = service_dacl(&service)?;
    if dacl_allows_stop(&dacl, &account, full_sid) {
        return Ok(());
    }
    set_service_dacl(&service, &with_stop_ace(&dacl, &account))
}

/// Waits for the pipe at `path` to appear, as the agent's does a moment
/// after the service reports running, and says whether it did within
/// `limit`. Anything other than "not found" counts as there, so a pipe that
/// is there but busy does.
pub(crate) fn wait_for_pipe(path: &Path, limit: Duration) -> bool {
    let started = Instant::now();
    loop {
        match OpenOptions::new().read(true).write(true).open(path) {
            Err(source) if source.kind() == ErrorKind::NotFound => {}
            _ => return true,
        }
        if started.elapsed() >= limit {
            return false;
        }
        thread::sleep(PIPE_POLL_INTERVAL);
    }
}

/// Maps the service's state to the agent's state.
pub(crate) fn agent_state(state: ServiceState) -> AgentState {
    match state {
        ServiceState::Running => AgentState::Running(endpoint()),
        ServiceState::StartPending | ServiceState::ContinuePending => AgentState::Starting,
        ServiceState::StopPending | ServiceState::PausePending => AgentState::Stopping,
        // The agent does not accept pause requests, so Paused is not expected,
        // but a paused service answers no clients, the same as a stopped one.
        ServiceState::Stopped | ServiceState::Paused => AgentState::Stopped,
    }
}

/// Maps the service's startup type to the agent's.
pub(crate) fn startup_type(start_type: ServiceStartType) -> StartupType {
    match start_type {
        ServiceStartType::Disabled => StartupType::Disabled,
        ServiceStartType::OnDemand => StartupType::Manual,
        // System and boot start apply only to drivers, so they are not
        // expected here, but both start the service by themselves.
        ServiceStartType::AutoStart
        | ServiceStartType::SystemStart
        | ServiceStartType::BootStart => StartupType::Automatic,
    }
}

/// Where clients reach the agent while its service is running.
pub(crate) fn endpoint() -> Endpoint {
    Endpoint::NamedPipe(PathBuf::from(PIPE_PATH))
}

/// The process ID of the agent's service while it is running, or `None`
/// when it is not running or cannot be asked.
pub(crate) fn service_process_id() -> Option<u32> {
    let service = open_service(ServiceAccess::QUERY_STATUS, Operation::Status).ok()??;
    query_status(&service).ok()?.process_id
}

/// Opens the agent's service with `access`, or returns `None` when it is not
/// installed. `operation` names what the access is for, should Windows refuse
/// it.
fn open_service(access: ServiceAccess, operation: Operation) -> PlatformResult<Option<Service>> {
    let manager = ServiceManager::local_computer(None::<&OsStr>, ServiceManagerAccess::CONNECT)
        .map_err(|source| PlatformError::service_manager(into_io(source)))?;
    match manager.open_service(SERVICE_NAME, access) {
        Ok(service) => Ok(Some(service)),
        Err(source) => match win32_code(&source) {
            Some(ERROR_SERVICE_DOES_NOT_EXIST) => Ok(None),
            Some(ERROR_ACCESS_DENIED) => Err(PlatformError::access_denied(operation, SERVICE_NAME)),
            _ => Err(PlatformError::service_open(SERVICE_NAME, into_io(source))),
        },
    }
}

/// Opens the agent's service like [`open_service`], but treats a missing
/// service as an error.
fn open_installed_service(access: ServiceAccess, operation: Operation) -> PlatformResult<Service> {
    open_service(access, operation)?.ok_or_else(|| PlatformError::service_missing(SERVICE_NAME))
}

/// Reads the service's current status.
fn query_status(service: &Service) -> PlatformResult<ServiceStatus> {
    service
        .query_status()
        .map_err(|source| PlatformError::service_query(SERVICE_NAME, into_io(source)))
}

/// Reads the service's startup type.
fn query_start_type(service: &Service) -> PlatformResult<ServiceStartType> {
    service
        .query_config()
        .map(|config| config.start_type)
        .map_err(|source| PlatformError::service_query(SERVICE_NAME, into_io(source)))
}

/// Sets the service's startup type. `operation` names what the change is for,
/// should Windows refuse it.
fn change_start_type(
    service: &Service,
    start_type: ServiceStartType,
    operation: Operation,
) -> PlatformResult<()> {
    set_start_type(service, start_type).map_err(|source| {
        if is_access_denied(&source) {
            PlatformError::access_denied(operation, SERVICE_NAME)
        } else {
            PlatformError::service_configure(SERVICE_NAME, source)
        }
    })
}

/// Polls the service while it is in `pending`, and returns the first status
/// that is not.
///
/// This follows Microsoft's "Starting a Service" sample: it gives up once the
/// service's checkpoint has not advanced for longer than its wait hint, and
/// returns that last status. The caller checks whether the target state was
/// reached.
fn wait_while_pending(service: &Service, pending: ServiceState) -> PlatformResult<ServiceStatus> {
    let mut status = query_status(service)?;
    let mut checkpoint = status.checkpoint;
    let mut last_progress = Instant::now();
    while status.current_state == pending {
        thread::sleep(poll_interval(status.wait_hint));
        status = query_status(service)?;
        if status.checkpoint > checkpoint {
            checkpoint = status.checkpoint;
            last_progress = Instant::now();
        } else if last_progress.elapsed() > status.wait_hint {
            break;
        }
    }
    Ok(status)
}

/// How long to wait before polling a service again, given its wait hint.
pub(crate) fn poll_interval(wait_hint: Duration) -> Duration {
    (wait_hint / POLL_DIVISOR).clamp(MIN_POLL_INTERVAL, MAX_POLL_INTERVAL)
}

/// Changes only the service's startup type, leaving every other setting as it
/// is.
///
/// `windows-service`'s `change_config` rewrites the whole configuration,
/// including the executable path, so this calls `ChangeServiceConfigW`
/// directly instead.
fn set_start_type(service: &Service, start_type: ServiceStartType) -> io::Result<()> {
    // SAFETY: `service.raw_handle()` is an open service handle, which `service`
    // keeps alive for the whole call. Every pointer argument is null, which
    // `ChangeServiceConfigW` documents as "leave this setting unchanged", and
    // `SERVICE_NO_CHANGE` does the same for the service type and error control.
    let changed = unsafe {
        ChangeServiceConfigW(
            service.raw_handle(),
            SERVICE_NO_CHANGE,
            start_type.to_raw(),
            SERVICE_NO_CHANGE,
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
        )
    };
    if changed == FALSE {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// The Win32 error code inside a `windows-service` error, if it has one.
fn win32_code(error: &ServiceError) -> Option<u32> {
    match error {
        ServiceError::Winapi(source) => source
            .raw_os_error()
            .and_then(|code| u32::try_from(code).ok()),
        _ => None,
    }
}

/// Whether an I/O error is Windows refusing access.
fn is_access_denied(error: &io::Error) -> bool {
    error
        .raw_os_error()
        .and_then(|code| u32::try_from(code).ok())
        == Some(ERROR_ACCESS_DENIED)
}

/// Turns a `windows-service` error into an [`io::Error`], unwrapping the Win32
/// error when there is one, so this crate's errors do not expose
/// `windows-service` types.
fn into_io(error: ServiceError) -> io::Error {
    match error {
        ServiceError::Winapi(source) => source,
        other => io::Error::other(other),
    }
}
