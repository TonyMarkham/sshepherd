use crate::{
    cli::Cli,
    commands::{
        Command, key_type_argument::KeyTypeArgument, keys_command::KeysCommand,
        new_key_arguments::NewKeyArguments,
    },
};

use clap::{Error as ClapError, Parser};
use std::path::PathBuf;

/// The program name clap expects first on a command line.
const PROGRAM: &str = "sshepherd";

/// The subcommand group the key commands sit under.
const KEYS: &str = "keys";

/// The subcommand that only makes a key.
const GENERATE: &str = "generate";

/// The subcommand that makes a key and adds it.
const ADD_NEW: &str = "add-new";

/// A plain key name.
const NAME: &str = "github";

/// The option naming the kind of key.
const TYPE_OPTION: &str = "--type";

/// The value of [`TYPE_OPTION`] for an RSA key.
const RSA: &str = "rsa";

/// The option setting the key's comment.
const COMMENT_OPTION: &str = "--comment";

/// A comment to store with the key.
const COMMENT: &str = "work laptop";

/// The new-key arguments `subcommand` parses `rest` into, or `None` when it
/// parses into some other command.
fn parsed(subcommand: &str, rest: &[&str]) -> Result<Option<NewKeyArguments>, ClapError> {
    let start = [PROGRAM, KEYS, subcommand];
    let cli = Cli::try_parse_from(start.iter().chain(rest))?;
    Ok(match cli.command {
        Command::Keys {
            action: KeysCommand::Generate(arguments) | KeysCommand::AddNew(arguments),
        } => Some(arguments),
        _ => None,
    })
}

#[test]
fn given_every_option_when_add_new_parsed_then_all_kept() -> Result<(), ClapError> {
    // given
    let rest = [NAME, TYPE_OPTION, RSA, COMMENT_OPTION, COMMENT];

    // when
    let arguments = parsed(ADD_NEW, &rest)?;

    // then
    assert_eq!(
        arguments,
        Some(NewKeyArguments {
            name: Some(PathBuf::from(NAME)),
            key_type: KeyTypeArgument::Rsa,
            comment: Some(COMMENT.to_owned()),
        })
    );
    Ok(())
}

#[test]
fn given_nothing_when_add_new_parsed_then_ed25519_with_usual_name() -> Result<(), ClapError> {
    // given
    let rest = [];

    // when
    let arguments = parsed(ADD_NEW, &rest)?;

    // then
    assert_eq!(
        arguments,
        Some(NewKeyArguments {
            name: None,
            key_type: KeyTypeArgument::Ed25519,
            comment: None,
        })
    );
    Ok(())
}

#[test]
fn given_same_options_when_generate_parsed_then_same_arguments() -> Result<(), ClapError> {
    // given
    let rest = [NAME, TYPE_OPTION, RSA, COMMENT_OPTION, COMMENT];

    // when
    let generate = parsed(GENERATE, &rest)?;
    let add_new = parsed(ADD_NEW, &rest)?;

    // then
    assert!(generate.is_some());
    assert_eq!(generate, add_new);
    Ok(())
}
