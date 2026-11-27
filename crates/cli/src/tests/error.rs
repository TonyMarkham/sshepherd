use crate::error::Error as CliError;

use sshepherd_platform::{Error as PlatformError, Operation};

use error_location::ErrorLocation;
use std::{
    panic::Location,
    path::{Path, PathBuf},
};

/// The service name the platform errors below carry.
const SERVICE: &str = "ssh-agent";

/// Where a new private key was made.
const NEW_KEY: &str = "keys/id_new";

/// Where `ssh-add` was looked for.
const SSH_ADD: &str = "no-such-folder/ssh-add";

#[test]
fn given_disabled_service_when_converted_then_agent_disabled() {
    // given
    let source = PlatformError::ServiceDisabled {
        service: SERVICE,
        location: ErrorLocation::from(Location::caller()),
    };

    // when
    let error = CliError::from(source);

    // then
    assert!(matches!(error, CliError::AgentDisabled { .. }));
}

#[test]
fn given_refused_stop_when_converted_then_needs_elevation_for_stop() {
    // given
    let source = PlatformError::AccessDenied {
        operation: Operation::Stop,
        service: SERVICE,
        location: ErrorLocation::from(Location::caller()),
    };

    // when
    let error = CliError::from(source);

    // then
    assert!(matches!(
        error,
        CliError::NeedsElevation {
            operation: Operation::Stop,
            ..
        }
    ));
}

#[test]
fn given_other_platform_error_when_converted_then_kept_as_message() {
    // given
    let source = PlatformError::ServiceMissing {
        service: SERVICE,
        location: ErrorLocation::from(Location::caller()),
    };

    // when
    let error = CliError::from(source);

    // then
    assert!(matches!(error, CliError::Backend { .. }));
}

#[test]
fn given_key_made_but_not_added_when_shown_then_gives_keys_add_command() {
    // given
    let source = PlatformError::ProgramMissing {
        path: PathBuf::from(SSH_ADD),
        location: ErrorLocation::from(Location::caller()),
    };
    let path = Path::new(NEW_KEY);

    // when
    let shown = CliError::key_made_not_added(path, &source).to_string();

    // then
    assert!(shown.contains(&format!("`sshepherd keys add {}`", path.display())));
    assert!(shown.contains(&source.to_string()));
}
