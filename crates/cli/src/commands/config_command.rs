use crate::{
    commands::config_action::ConfigAction,
    error::{Error as CliError, Result as CliResult},
};

use sshepherd_core::{AgentBackend, Error as CoreError, KeyFileScan, ManagedBlock};
use sshepherd_platform::{IDENTITY_AGENT_PATH, copy_file_access};

use std::{
    fs::{self, File},
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
};

/// The name of `ssh`'s per-user configuration file, in the `.ssh` folder.
const CONFIG_FILE_NAME: &str = "config";

/// The `ssh_config` keyword that names where `ssh` looks for its agent.
const IDENTITY_AGENT_KEYWORD: &str = "IdentityAgent";

/// How each line of the block is indented when `config` shows it.
const BLOCK_INDENT: &str = "  ";

/// What `config` says, before the file's path, when the file's block is
/// already as it should be.
const UP_TO_DATE_PREFIX: &str = "the sshepherd block in";

/// What `config` says after the file's path when its block is already as it
/// should be.
const UP_TO_DATE_SUFFIX: &str = "is already up to date";

/// What `config` says when `ssh` already finds the agent and the file has no
/// block.
const NOTHING_TO_ADD_MESSAGE: &str = "nothing to add: ssh already finds the SSH agent";

/// What `config` says after the file's path, before showing the block.
const GETS_BLOCK_SUFFIX: &str = "gets this block:";

/// What `config --dry-run` says instead of writing.
const DRY_RUN_MESSAGE: &str = "nothing written, because of --dry-run";

/// What `config` says, before the file's path, once it has added the block.
const ADDED_PREFIX: &str = "added the sshepherd block to";

/// What `config` says, before the file's path, once it has updated the block.
const UPDATED_PREFIX: &str = "updated the sshepherd block in";

/// What the new contents are first written to, added to the file's own
/// name, so that they are whole on disk before they replace the file.
const PENDING_SUFFIX: &str = ".sshepherd-new";

/// The block `config` keeps in `~/.ssh/config`: one `IdentityAgent` line
/// naming the native agent's pipe, which every host uses because the block
/// comes before any `Host` line.
pub(crate) fn managed_block() -> ManagedBlock {
    ManagedBlock::new(vec![format!(
        "{IDENTITY_AGENT_KEYWORD} {IDENTITY_AGENT_PATH}"
    )])
}

/// Adds or updates sshepherd's block in `~/.ssh/config` when `ssh` needs it
/// to find the agent, leaving the rest of the file as it is. With `dry_run`,
/// shows the block and writes nothing.
pub(crate) fn config<B>(backend: &B, dry_run: bool) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let folder = KeyFileScan::default_directory().ok_or_else(CliError::home_unknown)?;
    config_in(backend, &folder, dry_run)
}

/// Does what [`config`] does, to the `config` file in `folder`, which is
/// made if it's missing when the file is written.
///
/// # Errors
///
/// Returns [`CliError::ConfigRead`] or [`CliError::ConfigWrite`] when the
/// file can't be read or written, [`CliError::ConfigBlockUnterminated`] when
/// its block has no end marker, and the backend's error when it can't tell
/// whether `ssh` finds the agent.
pub(crate) fn config_in<B>(backend: &B, folder: &Path, dry_run: bool) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let path = folder.join(CONFIG_FILE_NAME);
    let existing = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(source) if source.kind() == ErrorKind::NotFound => String::new(),
        Err(source) => return Err(CliError::config_read(path, source)),
    };
    let block = managed_block();
    let action = config_action(&path, &existing, &block, backend.ssh_finds_agent()?)?;
    let done_prefix = match action {
        ConfigAction::UpToDate => {
            println!("{UP_TO_DATE_PREFIX} {} {UP_TO_DATE_SUFFIX}", path.display());
            return Ok(());
        }
        ConfigAction::NothingToAdd => {
            println!("{NOTHING_TO_ADD_MESSAGE}");
            return Ok(());
        }
        ConfigAction::Add => ADDED_PREFIX,
        ConfigAction::Update => UPDATED_PREFIX,
    };
    println!("{} {GETS_BLOCK_SUFFIX}", path.display());
    for line in block.lines() {
        println!("{BLOCK_INDENT}{line}");
    }
    if dry_run {
        println!("{DRY_RUN_MESSAGE}");
        return Ok(());
    }
    let updated = block
        .apply_to(&existing)
        .map_err(|_| CliError::config_block_unterminated(path.clone()))?;
    fs::create_dir_all(folder)
        .map_err(|source| CliError::key_folder_create(folder.to_path_buf(), source))?;
    write(&path, &updated)?;
    println!("{done_prefix} {}", path.display());
    Ok(())
}

/// What `config` does to the file at `path`, whose contents are `existing`,
/// to keep `block` in it. `ssh_finds_agent` says whether `ssh` finds the
/// agent as things are.
///
/// # Errors
///
/// Returns [`CliError::ConfigBlockUnterminated`] when the file has a start
/// marker and no end marker after it.
pub(crate) fn config_action(
    path: &Path,
    existing: &str,
    block: &ManagedBlock,
    ssh_finds_agent: bool,
) -> CliResult<ConfigAction> {
    match block.find(existing) {
        Ok(Some(found)) if block.matches(&found) => Ok(ConfigAction::UpToDate),
        Ok(Some(_)) => Ok(ConfigAction::Update),
        Ok(None) if ssh_finds_agent => Ok(ConfigAction::NothingToAdd),
        Ok(None) => Ok(ConfigAction::Add),
        Err(CoreError::ManagedBlockUnterminated { .. }) => {
            Err(CliError::config_block_unterminated(path.to_path_buf()))
        }
        Err(source) => Err(CliError::from(source)),
    }
}

/// Writes `contents` to the file at `path` without ever leaving it cut
/// short: the contents go to a file beside it, which then takes its place,
/// so a failed write leaves the file as it was. When `path` is a link, the
/// file it points to is replaced and the link stays. A file that was there
/// keeps its access list, because the file that replaces it is given that
/// list first; a new file gets its folder's.
pub(crate) fn write(path: &Path, contents: &str) -> CliResult<()> {
    let failed = |source| CliError::config_write(PathBuf::from(path), source);
    let (target, existed) = match fs::canonicalize(path) {
        Ok(target) => (target, true),
        Err(source) if source.kind() == ErrorKind::NotFound => (PathBuf::from(path), false),
        Err(source) => return Err(failed(source)),
    };
    let mut pending = target.clone().into_os_string();
    pending.push(PENDING_SUFFIX);
    let pending = PathBuf::from(pending);
    if let Err(source) = write_whole(&pending, contents)
        .and_then(|()| {
            if existed {
                copy_file_access(&target, &pending)
            } else {
                Ok(())
            }
        })
        .and_then(|()| fs::rename(&pending, &target))
    {
        // The file at `path` is as it was, and the write's own error is the
        // one to report, so failing to tidy the pending file away adds nothing.
        let _ = fs::remove_file(&pending);
        return Err(failed(source));
    }
    Ok(())
}

/// Writes `contents` to a new file at `path`, and waits until they are on
/// disk.
fn write_whole(path: &Path, contents: &str) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(contents.as_bytes())?;
    file.sync_all()
}
