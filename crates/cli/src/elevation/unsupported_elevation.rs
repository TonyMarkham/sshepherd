use crate::error::{Error as CliError, Result as CliResult};

use std::{ffi::OsString, process::ExitCode};

/// Elevation is Windows-only for now, so this always fails.
pub(crate) fn is_elevated() -> CliResult<bool> {
    Err(CliError::elevation_unsupported())
}

/// Elevation is Windows-only for now, so this always fails.
pub(crate) fn relaunch_elevated(_extra: &[OsString]) -> CliResult<ExitCode> {
    Err(CliError::elevation_unsupported())
}

/// Elevation is Windows-only for now, so this always fails.
pub(crate) fn attach_console(_parent: u32) -> CliResult<()> {
    Err(CliError::elevation_unsupported())
}
