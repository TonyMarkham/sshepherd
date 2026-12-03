use crate::{cli::Cli, commands::Invocation};

use clap::Parser;
use std::error::Error as StdError;

/// What a test that can fail returns.
type TestResult = Result<(), Box<dyn StdError>>;

/// The program's name, which comes first on a command line.
const PROGRAM: &str = "sshepherd";

/// A subcommand, for a command line clap accepts.
const SETUP: &str = "setup";

/// The flag that asks for administrator rights.
const ELEVATE_FLAG: &str = "--elevate";

/// The hidden flag the `--elevate` relaunch gives the elevated copy.
const ATTACH_CONSOLE_FLAG: &str = "--attach-console";

/// A process ID, as the relaunch gives it after `--attach-console`.
const PARENT_PROCESS: &str = "4242";

#[test]
fn given_attach_console_when_parsed_then_invocation_is_relaunched() -> TestResult {
    // given
    let arguments = [
        PROGRAM,
        SETUP,
        ELEVATE_FLAG,
        ATTACH_CONSOLE_FLAG,
        PARENT_PROCESS,
    ];

    // when
    let invocation = Cli::try_parse_from(arguments)?.invocation();

    // then
    assert_eq!(
        invocation,
        Invocation {
            elevate: true,
            relaunched: true,
        }
    );
    Ok(())
}

#[test]
fn given_no_attach_console_when_parsed_then_invocation_is_not_relaunched() -> TestResult {
    // given
    let arguments = [PROGRAM, SETUP, ELEVATE_FLAG];

    // when
    let invocation = Cli::try_parse_from(arguments)?.invocation();

    // then
    assert_eq!(
        invocation,
        Invocation {
            elevate: true,
            relaunched: false,
        }
    );
    Ok(())
}
