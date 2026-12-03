use crate::cli::ATTACH_CONSOLE_FLAG;

use std::{
    ffi::{OsStr, OsString},
    iter,
    os::windows::ffi::OsStrExt,
};

/// What a long flag starts with on the command line, before its name.
const LONG_FLAG_PREFIX: &str = "--";

/// U+0000, which ends a wide string passed to Windows.
pub(crate) const NUL: u16 = 0x0000;

/// U+0020 SPACE, which separates arguments on a Windows command line.
const SPACE: u16 = 0x0020;

/// U+0009 CHARACTER TABULATION, which also separates arguments.
const TAB: u16 = 0x0009;

/// U+000A LINE FEED, which an argument must be quoted to hold.
const LINE_FEED: u16 = 0x000A;

/// U+000B LINE TABULATION, which an argument must be quoted to hold.
const LINE_TABULATION: u16 = 0x000B;

/// U+0022 QUOTATION MARK, which starts and ends a quoted argument.
const QUOTE: u16 = 0x0022;

/// U+005C REVERSE SOLIDUS, which escapes a quotation mark.
const BACKSLASH: u16 = 0x005C;

/// The arguments an elevated copy of sshepherd gets: `own`, this process's
/// own arguments, then `extra`, then the hidden `--attach-console` flag with
/// `parent`, this process's ID, so the copy writes to this terminal.
pub(crate) fn elevated_arguments(
    own: impl IntoIterator<Item = OsString>,
    extra: &[OsString],
    parent: u32,
) -> Vec<OsString> {
    let mut args: Vec<OsString> = own.into_iter().collect();
    args.extend_from_slice(extra);
    args.push(OsString::from(format!(
        "{LONG_FLAG_PREFIX}{ATTACH_CONSOLE_FLAG}"
    )));
    args.push(OsString::from(parent.to_string()));
    args
}

/// Joins `args` into one NUL-terminated wide command line, quoted so that
/// Windows splits it back into exactly the same arguments.
///
/// The rules are those of `CommandLineToArgvW` and the Microsoft C runtime,
/// described in Microsoft's "Parsing C command-line arguments": backslashes
/// are literal unless they come before a quotation mark, where each pair
/// becomes one backslash and an odd one escapes the quotation mark.
pub(crate) fn command_line(args: &[OsString]) -> Vec<u16> {
    let mut line = Vec::new();
    for (index, arg) in args.iter().enumerate() {
        if index > 0 {
            line.push(SPACE);
        }
        push_quoted(&mut line, arg);
    }
    line.push(NUL);
    line
}

/// `value` as a NUL-terminated wide string.
pub(crate) fn wide_nul(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain(iter::once(NUL)).collect()
}

/// Appends `arg` to `line`, quoted only when it has to be.
fn push_quoted(line: &mut Vec<u16>, arg: &OsStr) {
    let units: Vec<u16> = arg.encode_wide().collect();
    let needs_quotes = units.is_empty()
        || units
            .iter()
            .any(|unit| matches!(*unit, SPACE | TAB | LINE_FEED | LINE_TABULATION | QUOTE));
    if !needs_quotes {
        line.extend_from_slice(&units);
        return;
    }
    line.push(QUOTE);
    let mut backslashes: usize = 0;
    for unit in units {
        match unit {
            BACKSLASH => backslashes = backslashes.saturating_add(1),
            QUOTE => {
                // Double the backslashes before a quotation mark, then add one
                // more to escape it.
                push_backslashes(line, backslashes.saturating_mul(2).saturating_add(1));
                line.push(QUOTE);
                backslashes = 0;
            }
            other => {
                push_backslashes(line, backslashes);
                line.push(other);
                backslashes = 0;
            }
        }
    }
    // Backslashes before the closing quotation mark are doubled, so it still
    // ends the argument.
    push_backslashes(line, backslashes.saturating_mul(2));
    line.push(QUOTE);
}

/// Appends `count` backslashes to `line`.
fn push_backslashes(line: &mut Vec<u16>, count: usize) {
    line.extend(iter::repeat_n(BACKSLASH, count));
}
