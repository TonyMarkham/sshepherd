mod result;

// ---------------------------------------------------------------------------------------------- //

pub(crate) use crate::error::result::Result;

// ---------------------------------------------------------------------------------------------- //

use sshepherd_core::{AgentState, Error as CoreError, KeyFingerprint};
#[cfg(windows)]
use sshepherd_platform::INSTALL_HINT;
use sshepherd_platform::{Error as PlatformError, Operation};

use error_location::ErrorLocation;
use std::{
    fmt::Display,
    io,
    panic::Location,
    path::{Path, PathBuf},
    process::ExitStatus,
};

/// Every error this crate reports to the user.
///
/// Each elevation error exists only on the platforms that raise it: the
/// Windows ones on Windows, and `ElevationUnsupported` everywhere
/// else.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    /// The operating system's agent backend failed.
    #[error("{message} {location}")]
    Backend {
        /// The backend's error, kept as its message.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// Talking to the running agent failed.
    #[error("{message} {location}")]
    Agent {
        /// The agent client's error, kept as its message.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The agent is disabled, so it cannot start and autostart cannot apply.
    #[error("the SSH agent is disabled; run `sshepherd enable --elevate` first {location}")]
    AgentDisabled {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The agent is enabled but not running, so there is nothing to talk to.
    #[error("the SSH agent is {state}; run `sshepherd start` first {location}")]
    AgentNotRunning {
        /// What the agent is doing instead.
        state: AgentState,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The agent is not installed, so there is nothing to talk to. On
    /// Windows the message also says how to install it.
    #[cfg_attr(
        windows,
        error("the SSH agent is not installed; {} {location}", INSTALL_HINT)
    )]
    #[cfg_attr(not(windows), error("the SSH agent is not installed {location}"))]
    AgentNotInstalled {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The agent stopped reporting progress before it finished starting.
    #[error("the SSH agent stopped making progress while starting {location}")]
    StartStalled {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The agent stopped reporting progress before it finished stopping.
    #[error("the SSH agent stopped making progress while stopping {location}")]
    StopStalled {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The key named on the command line is not one the agent holds.
    #[error(
        "the SSH agent does not hold {fingerprint}; `sshepherd keys list` shows the keys it does {location}"
    )]
    KeyNotInAgent {
        /// The key's fingerprint.
        fingerprint: KeyFingerprint,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The agent refused to lock.
    #[error(
        "the SSH agent refused to lock; it may be locked already, or may not allow locking {location}"
    )]
    LockRefused {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The agent refused to unlock.
    #[error(
        "the SSH agent refused to unlock; the passphrase may be wrong, or the agent was not locked; `sshepherd keys unlock` tries again {location}"
    )]
    UnlockRefused {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The agent closed the connection instead of answering a lock or unlock
    /// request, as the Windows agent does, because it does not handle them.
    #[error("the SSH agent doesn't support locking {location}")]
    LockingUnsupported {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The command must ask for a passphrase, but there is no terminal to ask
    /// at, so it stops at once instead of waiting forever.
    #[error("{command} needs a terminal to ask for a passphrase {location}")]
    NoTerminal {
        /// The sshepherd command as typed, such as `keys lock`.
        command: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The new passphrase was empty, which would lock out nobody.
    #[error("an empty passphrase is not allowed, so the SSH agent was not locked {location}")]
    PassphraseEmpty {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The new passphrase was typed differently the second time.
    #[error("the two passphrases differ, so the SSH agent was not locked {location}")]
    PassphraseMismatch {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The passphrase could not be read from the terminal.
    #[error("failed to read the passphrase from the terminal: {source} {location}")]
    PassphraseRead {
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from reading the terminal.
        #[source]
        source: io::Error,
    },

    /// The new key's name ends in `.pub`, which is the public key's name.
    #[error(
        "{} names a public key; give the private key's name, without .pub, and the .pub is made beside it {location}",
        .path.display()
    )]
    KeyNameIsPublic {
        /// The name that was given.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The home folder is unknown, so there is no `.ssh` folder to put a new
    /// key in or to look for a key file in.
    #[error("could not find your home folder, so give the key file's full path {location}")]
    KeyFolderUnknown {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The private key file to add is not there.
    #[error(
        "there is no private key file at {}; `sshepherd keys list` shows your key files {location}",
        .path.display()
    )]
    PrivateKeyMissing {
        /// Where the private key was looked for.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// No key file in the `.ssh` folder has the fingerprint given.
    #[error(
        "no key file in {} has the fingerprint {fingerprint}; give the key file's path instead {location}",
        .folder.display()
    )]
    FingerprintNotOnDisk {
        /// The fingerprint that was given.
        fingerprint: KeyFingerprint,
        /// The folder that was searched.
        folder: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// `keys add` was given no key, and none of the standard key files is in
    /// the `.ssh` folder.
    #[error(
        "no standard key files in {}; `sshepherd keys generate` makes one {location}",
        .folder.display()
    )]
    NoStandardKeys {
        /// The folder that was searched.
        folder: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// `ssh-add` ran but did not add the key, as for a wrong passphrase.
    #[error(
        "ssh-add stopped with {status}; its message above says why, and `sshepherd keys add {}` tries again {location}",
        .path.display()
    )]
    SshAddFailed {
        /// How `ssh-add` ended.
        status: ExitStatus,
        /// The private key it was given.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// A new key was made but could not be added to the agent.
    #[error(
        "the new key at {} was made but not added to the SSH agent: {message}; `sshepherd keys add {}` adds it {location}",
        .path.display(),
        .path.display()
    )]
    KeyMadeNotAdded {
        /// The new private key.
        path: PathBuf,
        /// Why it was not added, from `ssh-add`.
        message: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// A file the new key would write is already there.
    #[error(
        "{} already exists, so no key was made; give the new key another name, such as `github` {location}",
        .path.display()
    )]
    KeyFileExists {
        /// The file that is already there.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// Whether a file the new key would write is already there could not be
    /// checked.
    #[error("failed to check whether {} exists: {source} {location}", .path.display())]
    KeyPathCheck {
        /// The file that was checked.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from checking it.
        #[source]
        source: io::Error,
    },

    /// The `.ssh` folder could not be made.
    #[error("failed to make the folder {}: {source} {location}", .path.display())]
    KeyFolderCreate {
        /// The folder that could not be made.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from making it.
        #[source]
        source: io::Error,
    },

    /// The home folder is unknown, so no `.ssh` folder could be searched for
    /// key files.
    #[error("could not find your home folder, so no key files were looked for {location}")]
    HomeUnknown {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// `~/.ssh/config` could not be read.
    #[cfg(windows)]
    #[error("failed to read {}: {source} {location}", .path.display())]
    ConfigRead {
        /// The file that could not be read.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from reading it.
        #[source]
        source: io::Error,
    },

    /// `~/.ssh/config` could not be written.
    #[cfg(windows)]
    #[error("failed to write {}: {source} {location}", .path.display())]
    ConfigWrite {
        /// The file that could not be written.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from writing it.
        #[source]
        source: io::Error,
    },

    /// `~/.ssh/config` holds sshepherd's start marker with no end marker
    /// after it, so where its block ends is unknown and nothing is written.
    #[cfg(windows)]
    #[error(
        "the sshepherd block in {} has no end marker; remove its start marker, then run `sshepherd config` again {location}",
        .path.display()
    )]
    ConfigBlockUnterminated {
        /// The file holding the block.
        path: PathBuf,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// `env --shell` named a shell sshepherd can't write code for.
    #[cfg(windows)]
    #[error("unknown shell {name}; give --shell bash, zsh, fish or powershell {location}")]
    UnknownShell {
        /// The name that was given.
        name: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// One of `setup`'s changes failed, so it and the changes after it were
    /// not made.
    #[cfg(windows)]
    #[error("setup stopped at {change}: {reason} {location}")]
    SetupStopped {
        /// The change that failed, in `setup`'s own words.
        change: &'static str,
        /// Why it failed.
        reason: String,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The command is not built for this operating system yet.
    #[cfg(not(windows))]
    #[error("{command} is not built for this operating system yet {location}")]
    NotBuiltHere {
        /// The command as typed, such as `setup`.
        command: &'static str,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The operation needs administrator rights that this process does not
    /// have.
    #[error("{operation} needs administrator rights; run it again with --elevate {location}")]
    NeedsElevation {
        /// The operation that was refused.
        operation: Operation,
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// `--elevate` was given on a platform where sshepherd cannot elevate yet.
    #[cfg(not(windows))]
    #[error("--elevate is not supported on this platform yet {location}")]
    ElevationUnsupported {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// Whether this process has administrator rights could not be read.
    #[cfg(windows)]
    #[error("failed to check whether sshepherd has administrator rights: {source} {location}")]
    ElevationCheck {
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from reading the process token.
        #[source]
        source: io::Error,
    },

    /// The path of sshepherd's own executable could not be found.
    #[cfg(windows)]
    #[error("failed to find sshepherd's own executable: {source} {location}")]
    CurrentExe {
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from looking it up.
        #[source]
        source: io::Error,
    },

    /// The current directory could not be read, so the elevated copy could
    /// not be started in it.
    #[cfg(windows)]
    #[error("failed to read the current directory: {source} {location}")]
    CurrentDir {
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from reading it.
        #[source]
        source: io::Error,
    },

    /// The user declined the UAC prompt.
    #[cfg(windows)]
    #[error("the administrator prompt was declined {location}")]
    ElevationDeclined {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// sshepherd could not be started with administrator rights.
    #[cfg(windows)]
    #[error("failed to start sshepherd with administrator rights: {source} {location}")]
    ElevationLaunch {
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from starting it.
        #[source]
        source: io::Error,
    },

    /// Windows reported the elevated copy as started but gave no process to
    /// wait for.
    #[cfg(windows)]
    #[error(
        "Windows started sshepherd with administrator rights but gave no process to wait for {location}"
    )]
    ElevationNoProcess {
        /// Where the error was raised.
        location: ErrorLocation,
    },

    /// The elevated copy could not be waited for, or its exit code could not
    /// be read.
    #[cfg(windows)]
    #[error("failed to wait for the elevated sshepherd to finish: {source} {location}")]
    ElevationWait {
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from waiting.
        #[source]
        source: io::Error,
    },

    /// The elevated copy could not attach to the console of the sshepherd
    /// that started it.
    #[cfg(windows)]
    #[error("failed to attach to the console of process {parent}: {source} {location}")]
    ConsoleAttach {
        /// The process whose console was asked for.
        parent: u32,
        /// Where the error was raised.
        location: ErrorLocation,
        /// The error from attaching.
        #[source]
        source: io::Error,
    },
}

impl Error {
    /// Builds [`Error::AgentDisabled`], recording the caller's location.
    #[track_caller]
    pub(crate) fn agent_disabled() -> Self {
        Self::AgentDisabled {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::AgentNotRunning`], recording the caller's location.
    #[track_caller]
    pub(crate) fn agent_not_running(state: AgentState) -> Self {
        Self::AgentNotRunning {
            state,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::AgentNotInstalled`], recording the caller's location.
    #[track_caller]
    pub(crate) fn agent_not_installed() -> Self {
        Self::AgentNotInstalled {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::KeyNotInAgent`], recording the caller's location.
    #[track_caller]
    pub(crate) fn key_not_in_agent(fingerprint: KeyFingerprint) -> Self {
        Self::KeyNotInAgent {
            fingerprint,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::LockRefused`], recording the caller's location.
    #[track_caller]
    pub(crate) fn lock_refused() -> Self {
        Self::LockRefused {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::UnlockRefused`], recording the caller's location.
    #[track_caller]
    pub(crate) fn unlock_refused() -> Self {
        Self::UnlockRefused {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::LockingUnsupported`], recording the caller's location.
    #[track_caller]
    pub(crate) fn locking_unsupported() -> Self {
        Self::LockingUnsupported {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::NoTerminal`] for `command`, recording the caller's
    /// location.
    #[track_caller]
    pub(crate) fn no_terminal(command: &'static str) -> Self {
        Self::NoTerminal {
            command,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::PassphraseEmpty`], recording the caller's location.
    #[track_caller]
    pub(crate) fn passphrase_empty() -> Self {
        Self::PassphraseEmpty {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::PassphraseMismatch`], recording the caller's location.
    #[track_caller]
    pub(crate) fn passphrase_mismatch() -> Self {
        Self::PassphraseMismatch {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::PassphraseRead`], recording the caller's location.
    #[track_caller]
    pub(crate) fn passphrase_read(source: io::Error) -> Self {
        Self::PassphraseRead {
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::KeyNameIsPublic`], recording the caller's location.
    #[track_caller]
    pub(crate) fn key_name_is_public(path: PathBuf) -> Self {
        Self::KeyNameIsPublic {
            path,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::KeyFolderUnknown`], recording the caller's location.
    #[track_caller]
    pub(crate) fn key_folder_unknown() -> Self {
        Self::KeyFolderUnknown {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::PrivateKeyMissing`], recording the caller's location.
    #[track_caller]
    pub(crate) fn private_key_missing(path: PathBuf) -> Self {
        Self::PrivateKeyMissing {
            path,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::FingerprintNotOnDisk`], recording the caller's location.
    #[track_caller]
    pub(crate) fn fingerprint_not_on_disk(fingerprint: KeyFingerprint, folder: PathBuf) -> Self {
        Self::FingerprintNotOnDisk {
            fingerprint,
            folder,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::NoStandardKeys`], recording the caller's location.
    #[track_caller]
    pub(crate) fn no_standard_keys(folder: PathBuf) -> Self {
        Self::NoStandardKeys {
            folder,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::SshAddFailed`], recording the caller's location.
    #[track_caller]
    pub(crate) fn ssh_add_failed(status: ExitStatus, path: PathBuf) -> Self {
        Self::SshAddFailed {
            status,
            path,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::KeyMadeNotAdded`] from the error that stopped the new
    /// key at `path` being added, keeping that error as its message and
    /// recording the caller's location.
    #[track_caller]
    pub(crate) fn key_made_not_added(path: &Path, source: &dyn Display) -> Self {
        Self::KeyMadeNotAdded {
            path: path.to_path_buf(),
            message: source.to_string(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::KeyFileExists`], recording the caller's location.
    #[track_caller]
    pub(crate) fn key_file_exists(path: PathBuf) -> Self {
        Self::KeyFileExists {
            path,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::KeyPathCheck`], recording the caller's location.
    #[track_caller]
    pub(crate) fn key_path_check(path: PathBuf, source: io::Error) -> Self {
        Self::KeyPathCheck {
            path,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::KeyFolderCreate`], recording the caller's location.
    #[track_caller]
    pub(crate) fn key_folder_create(path: PathBuf, source: io::Error) -> Self {
        Self::KeyFolderCreate {
            path,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::HomeUnknown`], recording the caller's location.
    #[track_caller]
    pub(crate) fn home_unknown() -> Self {
        Self::HomeUnknown {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ConfigRead`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn config_read(path: PathBuf, source: io::Error) -> Self {
        Self::ConfigRead {
            path,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::ConfigWrite`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn config_write(path: PathBuf, source: io::Error) -> Self {
        Self::ConfigWrite {
            path,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::ConfigBlockUnterminated`], recording the caller's
    /// location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn config_block_unterminated(path: PathBuf) -> Self {
        Self::ConfigBlockUnterminated {
            path,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::UnknownShell`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn unknown_shell(name: String) -> Self {
        Self::UnknownShell {
            name,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::SetupStopped`] from the error that stopped `change`,
    /// keeping that error as its reason and recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn setup_stopped(change: &'static str, source: &dyn Display) -> Self {
        Self::SetupStopped {
            change,
            reason: source.to_string(),
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::NotBuiltHere`] for `command`, recording the caller's
    /// location.
    #[cfg(not(windows))]
    #[track_caller]
    pub(crate) fn not_built_here(command: &'static str) -> Self {
        Self::NotBuiltHere {
            command,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::NeedsElevation`] for `operation`, recording the
    /// caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn needs_elevation(operation: Operation) -> Self {
        Self::NeedsElevation {
            operation,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ElevationUnsupported`], recording the caller's location.
    #[cfg(not(windows))]
    #[track_caller]
    pub(crate) fn elevation_unsupported() -> Self {
        Self::ElevationUnsupported {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ElevationCheck`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn elevation_check(source: io::Error) -> Self {
        Self::ElevationCheck {
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::CurrentExe`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn current_exe(source: io::Error) -> Self {
        Self::CurrentExe {
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::CurrentDir`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn current_dir(source: io::Error) -> Self {
        Self::CurrentDir {
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::ElevationDeclined`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn elevation_declined() -> Self {
        Self::ElevationDeclined {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ElevationLaunch`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn elevation_launch(source: io::Error) -> Self {
        Self::ElevationLaunch {
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::ElevationNoProcess`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn elevation_no_process() -> Self {
        Self::ElevationNoProcess {
            location: ErrorLocation::from(Location::caller()),
        }
    }

    /// Builds [`Error::ElevationWait`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn elevation_wait(source: io::Error) -> Self {
        Self::ElevationWait {
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }

    /// Builds [`Error::ConsoleAttach`], recording the caller's location.
    #[cfg(windows)]
    #[track_caller]
    pub(crate) fn console_attach(parent: u32, source: io::Error) -> Self {
        Self::ConsoleAttach {
            parent,
            location: ErrorLocation::from(Location::caller()),
            source,
        }
    }
}

impl From<CoreError> for Error {
    /// Keeps `sshepherd-core`'s error as its message in [`Error::Agent`].
    /// Records the caller's location, which for `?` is where `?` is used.
    #[track_caller]
    fn from(source: CoreError) -> Self {
        Self::Agent {
            message: source.to_string(),
            location: ErrorLocation::from(Location::caller()),
        }
    }
}

impl From<PlatformError> for Error {
    /// Turns the platform errors that a feature's definition words itself
    /// into this crate's own: [`Error::AgentDisabled`] for a disabled agent,
    /// [`Error::AgentNotInstalled`] for a missing one, [`Error::StartStalled`]
    /// and [`Error::StopStalled`] for one that stopped making progress, and
    /// [`Error::NeedsElevation`] for a refused operation. Every other error is
    /// kept as its message in [`Error::Backend`]. Records the caller's
    /// location, which for `?` is where `?` is used.
    #[track_caller]
    fn from(source: PlatformError) -> Self {
        let location = ErrorLocation::from(Location::caller());
        match &source {
            PlatformError::ServiceDisabled { .. } => Self::AgentDisabled { location },
            PlatformError::ServiceMissing { .. } => Self::AgentNotInstalled { location },
            PlatformError::ServiceStalled {
                operation: Operation::Start,
                ..
            } => Self::StartStalled { location },
            PlatformError::ServiceStalled {
                operation: Operation::Stop,
                ..
            } => Self::StopStalled { location },
            PlatformError::AccessDenied { operation, .. } => Self::NeedsElevation {
                operation: *operation,
                location,
            },
            _ => Self::Backend {
                message: source.to_string(),
                location,
            },
        }
    }
}
