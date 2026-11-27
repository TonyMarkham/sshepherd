use crate::{
    commands::{autostart_state::AutostartState, keys_command::KeysCommand},
    error::{Error as CliError, Result as CliResult},
};

use sshepherd_core::AgentBackend;

use clap::Subcommand;

/// The subcommands sshepherd understands so far.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Show whether the native SSH agent is installed and running, and its
    /// startup type: disabled, manual or automatic.
    Status,
    /// Start the native SSH agent and show where clients can reach it. The
    /// agent must be enabled.
    Start,
    /// Stop the native SSH agent.
    Stop,
    /// Let the native SSH agent start when asked. Does not start it, and keeps
    /// autostart as it is.
    Enable,
    /// Stop the native SSH agent from starting at all. An agent that is
    /// running keeps running until it is stopped.
    Disable,
    /// Turn starting the native SSH agent at login or boot on or off. The
    /// agent must be enabled.
    Autostart {
        /// Whether the agent starts at login or boot.
        state: AutostartState,
    },
    /// Work with SSH keys: the key files in your .ssh folder, and the keys the
    /// SSH agent holds.
    Keys {
        #[command(subcommand)]
        action: KeysCommand,
    },
}

impl Command {
    /// Carries out this subcommand against `backend`.
    pub(crate) fn run<B>(&self, backend: &B) -> CliResult<()>
    where
        B: AgentBackend,
        CliError: From<B::Error>,
    {
        match self {
            Self::Status => {
                let status = backend.status()?;
                println!("{status}");
            }
            Self::Start => {
                let endpoint = backend.start()?;
                println!("{endpoint}");
            }
            Self::Stop => backend.stop()?,
            Self::Enable => backend.enable()?,
            Self::Disable => backend.disable()?,
            Self::Autostart { state } => {
                backend.set_autostart(matches!(state, AutostartState::On))?;
            }
            Self::Keys { action } => action.run(backend)?,
        }
        Ok(())
    }
}
