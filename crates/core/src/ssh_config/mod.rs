//! sshepherd's own part of `ssh`'s configuration: the [`ManagedBlock`] it
//! keeps between two marker comments in `~/.ssh/config`, leaving the rest of
//! the file as the user wrote it.

mod managed_block;

pub use crate::ssh_config::managed_block::ManagedBlock;
