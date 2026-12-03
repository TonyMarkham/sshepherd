use crate::commands::{Command, Invocation};

use clap::Parser;

/// The long name of the hidden flag that tells an elevated copy of sshepherd
/// which console to write to. The relaunch in `elevation` passes it, so both
/// sides use this constant.
pub(crate) const ATTACH_CONSOLE_FLAG: &str = "attach-console";

/// Detect, start, stop and configure the SSH agent on Windows, Linux and
/// macOS.
#[derive(Debug, Parser)]
#[command(name = env!("CARGO_BIN_NAME"), version)]
pub(crate) struct Cli {
    /// Ask for administrator rights, with a UAC prompt, and run the command
    /// with them. Does nothing when sshepherd already has them.
    #[arg(long, global = true)]
    pub(crate) elevate: bool,

    /// The process whose console this elevated copy of sshepherd writes to.
    /// Only the `--elevate` relaunch passes it.
    #[arg(long = ATTACH_CONSOLE_FLAG, global = true, hide = true)]
    pub(crate) attach_console: Option<u32>,

    #[command(subcommand)]
    pub(crate) command: Command,
}

impl Cli {
    /// How sshepherd was started, for the subcommand: whether `--elevate` was
    /// given, and whether this is the elevated copy a relaunch started, which
    /// `--attach-console` marks.
    pub(crate) const fn invocation(&self) -> Invocation {
        Invocation {
            elevate: self.elevate,
            relaunched: self.attach_console.is_some(),
        }
    }
}
