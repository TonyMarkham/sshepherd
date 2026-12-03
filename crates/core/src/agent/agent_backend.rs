use crate::{AgentStatus, DetectedAgent, Endpoint, SetupChange, SetupChangeKind};

use std::error::Error as StdError;

/// Controls the SSH agent that one operating system provides.
///
/// The platform crate implements this once for each operating system. Key
/// operations (list, add, remove, lock) are not part of this trait, because
/// they speak the SSH agent protocol, which is the same on every operating
/// system.
pub trait AgentBackend {
    /// The error this backend reports. Each backend raises its own crate's
    /// error, so callers convert it with `From` like any other crate's error.
    type Error: StdError;

    /// Finds every agent on this machine that could answer SSH clients,
    /// including competing ones such as GNOME Keyring or 1Password.
    #[must_use]
    fn detect(&self) -> Vec<DetectedAgent>;

    /// Reports whether the native agent is installed, enabled and running.
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the agent's state cannot be read.
    fn status(&self) -> Result<AgentStatus, Self::Error>;

    /// Starts the native agent and returns where clients can reach it.
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the agent cannot be started.
    fn start(&self) -> Result<Endpoint, Self::Error>;

    /// Stops the native agent.
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the agent cannot be stopped.
    fn stop(&self) -> Result<(), Self::Error>;

    /// Lets the native agent start when asked. A disabled agent becomes
    /// [`StartupType::Manual`](crate::StartupType::Manual), and an agent that
    /// is already enabled keeps its startup type, autostart included.
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the startup type cannot be read or changed.
    fn enable(&self) -> Result<(), Self::Error>;

    /// Stops the native agent from starting, whether asked or at login or
    /// boot. An agent that is running keeps running until it is stopped.
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the startup type cannot be changed.
    fn disable(&self) -> Result<(), Self::Error>;

    /// Turns starting the native agent by itself, at login or boot, on or
    /// off. Off leaves the agent enabled, so it still starts when asked.
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the agent is disabled, because autostart
    /// cannot apply until it is enabled, or if the startup type cannot be
    /// read or changed.
    fn set_autostart(&self, enabled: bool) -> Result<(), Self::Error>;

    /// Whether `ssh`, given its configuration and environment, looks for its
    /// agent where the native agent serves. True whether or not that agent is
    /// running.
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if where `ssh` looks cannot be worked out on
    /// this operating system.
    fn ssh_finds_agent(&self) -> Result<bool, Self::Error>;

    /// The changes `setup` makes for `account`, each saying whether it is
    /// already in place, in the order they are made. `None` means the account
    /// running sshepherd.
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the account is not one this operating
    /// system knows, if the agent is not installed, or if the settings the
    /// changes touch cannot be read.
    fn setup_changes(&self, account: Option<&str>) -> Result<Vec<SetupChange>, Self::Error>;

    /// Makes one change from [`setup_changes`](Self::setup_changes). Making a
    /// change that is already in place changes nothing.
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if the change cannot be made, such as when
    /// sshepherd lacks administrator rights, or if this backend does not know
    /// the change.
    fn make_setup_change(&self, change: &SetupChangeKind) -> Result<(), Self::Error>;
}
