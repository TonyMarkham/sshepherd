//! The subcommands sshepherd understands, and what each one does: the agent
//! commands in [`Command`], and the `keys` commands with the rows `keys list`
//! prints.

mod autostart_state;
pub(crate) mod command;
pub(crate) mod key_argument;
pub(crate) mod key_row;
pub(crate) mod key_type_argument;
pub(crate) mod keys_command;
pub(crate) mod new_key_arguments;
pub(crate) mod new_key_path;
pub(crate) mod passphrase;

pub(crate) use crate::commands::command::Command;
