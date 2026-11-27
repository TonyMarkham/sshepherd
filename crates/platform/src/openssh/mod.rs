//! The operating system's own OpenSSH programs: `ssh-keygen` for making key
//! pairs, which sets up each new file's permissions the way its `ssh`
//! expects, and `ssh-add` for adding them to the agent, which decrypts the
//! private key itself so sshepherd never reads it.

pub(crate) mod ssh_add;
pub(crate) mod ssh_keygen;
pub(crate) mod system_program;

pub use crate::openssh::{ssh_add::SshAdd, ssh_keygen::SshKeygen};
