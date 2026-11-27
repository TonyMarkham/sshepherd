//! The `sshepherd` command-line tool.

mod cli;
mod commands;
mod elevation;
mod error;
#[cfg(test)]
mod tests;

// -------------------------------------------------------------------------- //

use crate::{
    cli::Cli,
    elevation::{attach_console, is_elevated, relaunch_elevated},
    error::Result as CliResult,
};

use sshepherd_platform::NativeBackend;

use clap::Parser;
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Parses the arguments and runs the chosen subcommand against this
/// operating system's native agent.
///
/// With `--elevate` and no administrator rights yet, it instead runs the same
/// command again with them and returns that run's exit code.
fn run() -> CliResult<ExitCode> {
    let cli = Cli::parse();
    if let Some(parent) = cli.attach_console {
        attach_console(parent)?;
    }
    if cli.elevate && !is_elevated()? {
        return relaunch_elevated();
    }
    cli.command.run(&NativeBackend)?;
    Ok(ExitCode::SUCCESS)
}
