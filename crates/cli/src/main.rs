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
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => return parse_failure(&error),
    };
    match run(cli) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Prints clap's own message for `error`, and gives the exit code.
///
/// Clap reports `--help` and `--version` as errors too, though they are
/// requests that succeed, and it prints them on standard output. Every other
/// one is an argument error, which exits with 1, as every sshepherd error
/// does, rather than with clap's own 2.
fn parse_failure(error: &clap::Error) -> ExitCode {
    // Printing fails only when the terminal has gone, and then there is
    // nowhere left to report it.
    let _ = error.print();
    if error.use_stderr() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Runs the subcommand `cli` chose against this operating system's native
/// agent.
///
/// With `--elevate` and no administrator rights yet, it instead runs the same
/// command again with them and returns that run's exit code. `setup` is the
/// exception: it lists its changes first, then relaunches itself.
fn run(cli: Cli) -> CliResult<ExitCode> {
    if let Some(parent) = cli.attach_console {
        attach_console(parent)?;
    }
    if cli.elevate && !cli.command.relaunches_itself() && !is_elevated()? {
        return relaunch_elevated(&[]);
    }
    cli.command.run(&NativeBackend, &cli.invocation())
}
