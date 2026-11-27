use crate::{commands::passphrase::Passphrase, error::Error as CliError};

use zeroize::Zeroizing;

/// A passphrase typed the same way twice.
const PASSPHRASE: &str = "correct horse battery staple";

/// [`PASSPHRASE`] with a typing mistake.
const MISTYPED: &str = "correct horse battery stapel";

/// An empty passphrase, as pressing Enter at the prompt gives.
const EMPTY: &str = "";

#[test]
fn given_same_passphrase_twice_when_confirmed_then_kept() -> Result<(), CliError> {
    // given
    let first = Zeroizing::new(PASSPHRASE.to_owned());

    // when
    let passphrase = Passphrase::confirmed(first, PASSPHRASE)?;

    // then
    assert_eq!(passphrase.as_bytes(), PASSPHRASE.as_bytes());
    Ok(())
}

#[test]
fn given_different_second_passphrase_when_confirmed_then_mismatch() {
    // given
    let first = Zeroizing::new(PASSPHRASE.to_owned());

    // when
    let result = Passphrase::confirmed(first, MISTYPED);

    // then
    assert!(matches!(result, Err(CliError::PassphraseMismatch { .. })));
}

#[test]
fn given_empty_passphrase_twice_when_confirmed_then_empty() {
    // given
    let first = Zeroizing::new(EMPTY.to_owned());

    // when
    let result = Passphrase::confirmed(first, EMPTY);

    // then
    assert!(matches!(result, Err(CliError::PassphraseEmpty { .. })));
}

#[test]
fn given_passphrase_when_debug_printed_then_not_shown() -> Result<(), CliError> {
    // given
    let passphrase = Passphrase::confirmed(Zeroizing::new(PASSPHRASE.to_owned()), PASSPHRASE)?;

    // when
    let shown = format!("{passphrase:?}");

    // then
    assert!(!shown.contains(PASSPHRASE));
    Ok(())
}
