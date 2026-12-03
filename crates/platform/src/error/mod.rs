mod result;

// ---------------------------------------------------------------------------------------------- //

pub use crate::error::result::Result;

// ---------------------------------------------------------------------------------------------- //

use crate::operation::Operation;

use error_location::ErrorLocation;
use std::{io, panic::Location, path::PathBuf, process::ExitStatus};

/// Every error this crate reports.
///
/// The Windows service errors exist on every platform, so the enum is the same
/// everywhere, but only the Windows backend raises them. Their sources are
/// [`io::Error`]s, so nothing outside this crate depends on the
/// `windows-service` crate.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The operation has no implementation for this operating system yet.
    #[error("{operation} is not implemented on this platform yet {location}")]
    NotImplemented {
        /// The operation that was asked for.
        operation: Operation,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The Windows Service Control Manager could not be reached.
    #[error("failed to connect to the Windows service manager: {source} {location}")]
    ServiceManager {
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from connecting.
        #[source]
        source: io::Error,
    },

    /// The agent's Windows service is not installed.
    #[error(
        "the `{service}` service is not installed; add the OpenSSH Client optional feature {location}"
    )]
    ServiceMissing {
        /// The service that was looked for.
        service: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The agent's Windows service could not be opened.
    #[error("failed to open the `{service}` service: {source} {location}")]
    ServiceOpen {
        /// The service that failed to open.
        service: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from opening it.
        #[source]
        source: io::Error,
    },

    /// The state or configuration of the agent's Windows service could not be
    /// read.
    #[error("failed to query the `{service}` service: {source} {location}")]
    ServiceQuery {
        /// The service that failed to answer.
        service: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from querying it.
        #[source]
        source: io::Error,
    },

    /// The agent's Windows service could not be started.
    #[error("failed to start the `{service}` service: {source} {location}")]
    ServiceStart {
        /// The service that failed to start.
        service: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from starting it.
        #[source]
        source: io::Error,
    },

    /// The agent's Windows service could not be stopped.
    #[error("failed to stop the `{service}` service: {source} {location}")]
    ServiceStop {
        /// The service that failed to stop.
        service: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from stopping it.
        #[source]
        source: io::Error,
    },

    /// The startup type of the agent's Windows service could not be changed.
    #[error("failed to change the startup type of the `{service}` service: {source} {location}")]
    ServiceConfigure {
        /// The service whose startup type failed to change.
        service: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from changing it.
        #[source]
        source: io::Error,
    },

    /// The agent's Windows service cannot start because its startup type is
    /// Disabled.
    #[error(
        "the `{service}` service is disabled; an administrator must set its startup type to Manual or Automatic first {location}"
    )]
    ServiceDisabled {
        /// The disabled service.
        service: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// Windows refused the operation because this process is not elevated.
    #[error(
        "{operation} needs administrator rights for the `{service}` service; run sshepherd from an elevated terminal {location}"
    )]
    AccessDenied {
        /// The operation that was refused.
        operation: Operation,
        /// The service it was refused on.
        service: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The agent's Windows service stopped reporting progress before it
    /// reached the state the operation asked for.
    #[error("the `{service}` service stopped making progress during {operation} {location}")]
    ServiceStalled {
        /// The operation that was waiting.
        operation: Operation,
        /// The service that stalled.
        service: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The variable naming the Windows folder is not set, so a Windows
    /// OpenSSH program could not be found.
    #[error(
        "the {variable} environment variable is not set, so {program} could not be found {location}"
    )]
    SystemRootUnknown {
        /// The variable that was read.
        variable: &'static str,
        /// The program that was looked for.
        program: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// An OpenSSH program is not installed where it was looked for.
    #[error("{} was not found; install the OpenSSH client first {location}", .path.display())]
    ProgramMissing {
        /// Where the program was looked for.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// An OpenSSH program could not be started.
    #[error("failed to start {}: {source} {location}", .path.display())]
    ProgramLaunch {
        /// The program that was run.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from starting it.
        #[source]
        source: io::Error,
    },

    /// An OpenSSH program ran but reported a failure. It prints its own
    /// reason to the terminal it shares with sshepherd.
    #[error("{program} stopped with {status}; its message above says why {location}")]
    ProgramFailed {
        /// The program that failed.
        program: &'static str,
        /// How it ended.
        status: ExitStatus,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The account running sshepherd could not be read from its process.
    #[error("could not read which account is running sshepherd: {source} {location}")]
    AccountUnknown {
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from reading the process's token.
        #[source]
        source: io::Error,
    },

    /// Text that should name a Windows account by its SID does not.
    #[error("{account} is not a Windows account SID {location}")]
    AccountInvalid {
        /// The text that was given.
        account: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// Who may control the agent's Windows service could not be read.
    #[error("failed to read who may control the `{service}` service: {source} {location}")]
    SecurityRead {
        /// The service whose security descriptor failed to read.
        service: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from reading it.
        #[source]
        source: io::Error,
    },

    /// Who may control the agent's Windows service could not be changed.
    #[error("failed to change who may control the `{service}` service: {source} {location}")]
    SecurityWrite {
        /// The service whose security descriptor failed to change.
        service: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from changing it.
        #[source]
        source: io::Error,
    },
}

impl Error {
    /// Builds [`Error::NotImplemented`], recording the caller's location.
    #[track_caller]
    pub(crate) fn not_implemented(operation: Operation) -> Self {
        Self::NotImplemented {
            operation,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ServiceManager`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn service_manager(source: io::Error) -> Self {
        Self::ServiceManager {
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::ServiceMissing`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn service_missing(service: &'static str) -> Self {
        Self::ServiceMissing {
            service,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ServiceOpen`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn service_open(service: &'static str, source: io::Error) -> Self {
        Self::ServiceOpen {
            service,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::ServiceQuery`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn service_query(service: &'static str, source: io::Error) -> Self {
        Self::ServiceQuery {
            service,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::ServiceStart`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn service_start(service: &'static str, source: io::Error) -> Self {
        Self::ServiceStart {
            service,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::ServiceStop`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn service_stop(service: &'static str, source: io::Error) -> Self {
        Self::ServiceStop {
            service,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::ServiceConfigure`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn service_configure(service: &'static str, source: io::Error) -> Self {
        Self::ServiceConfigure {
            service,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::ServiceDisabled`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn service_disabled(service: &'static str) -> Self {
        Self::ServiceDisabled {
            service,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::AccessDenied`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn access_denied(operation: Operation, service: &'static str) -> Self {
        Self::AccessDenied {
            operation,
            service,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ServiceStalled`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn service_stalled(operation: Operation, service: &'static str) -> Self {
        Self::ServiceStalled {
            operation,
            service,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::SystemRootUnknown`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn system_root_unknown(variable: &'static str, program: &'static str) -> Self {
        Self::SystemRootUnknown {
            variable,
            program,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ProgramMissing`], recording the caller's location.
    #[track_caller]
    pub(crate) fn program_missing(path: PathBuf) -> Self {
        Self::ProgramMissing {
            path,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ProgramLaunch`], recording the caller's location.
    #[track_caller]
    pub(crate) fn program_launch(path: PathBuf, source: io::Error) -> Self {
        Self::ProgramLaunch {
            path,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::ProgramFailed`], recording the caller's location.
    #[track_caller]
    pub(crate) fn program_failed(program: &'static str, status: ExitStatus) -> Self {
        Self::ProgramFailed {
            program,
            status,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::AccountUnknown`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn account_unknown(source: io::Error) -> Self {
        Self::AccountUnknown {
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::AccountInvalid`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn account_invalid(account: String) -> Self {
        Self::AccountInvalid {
            account,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::SecurityRead`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn security_read(service: &'static str, source: io::Error) -> Self {
        Self::SecurityRead {
            service,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::SecurityWrite`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn security_write(service: &'static str, source: io::Error) -> Self {
        Self::SecurityWrite {
            service,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }
}
