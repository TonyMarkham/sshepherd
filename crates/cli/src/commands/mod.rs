//! The subcommands sshepherd understands, and what each one does: the agent
//! commands in [`Command`], the `keys` commands with the rows `keys list`
//! prints, and the `setup`, `config` and `env` commands that get the machine
//! and the shell ready for the agent.

mod autostart_state;
pub(crate) mod command;
#[cfg(windows)]
pub(crate) mod config_action;
#[cfg(windows)]
pub(crate) mod config_command;
pub(crate) mod env_arguments;
#[cfg(windows)]
pub(crate) mod env_command;
#[cfg(windows)]
pub(crate) mod env_output;
#[cfg(windows)]
pub(crate) mod env_shell;
pub(crate) mod invocation;
pub(crate) mod key_argument;
pub(crate) mod key_row;
pub(crate) mod key_type_argument;
pub(crate) mod keys_command;
pub(crate) mod new_key_arguments;
pub(crate) mod new_key_path;
pub(crate) mod passphrase;
pub(crate) mod setup_arguments;
#[cfg(windows)]
pub(crate) mod setup_command;
#[cfg(windows)]
pub(crate) mod setup_step;

pub(crate) use crate::commands::{command::Command, invocation::Invocation};
