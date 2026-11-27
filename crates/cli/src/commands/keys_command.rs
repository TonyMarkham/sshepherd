use crate::{
    commands::{
        key_argument::KeyArgument, key_row::key_rows, new_key_arguments::NewKeyArguments,
        new_key_path::NewKeyPath, passphrase::Passphrase,
    },
    error::{Error as CliError, Result as CliResult},
};

use sshepherd_core::{
    AgentBackend, AgentClient, AgentKey, AgentState, AgentStatus, AgentStream, Endpoint,
    Error as CoreError, KeyFileScan, KeyFingerprint, KeyType, PublicKeyFile, StartupType,
};
use sshepherd_platform::{Error as PlatformError, SshAdd, SshKeygen};

use clap::Subcommand;
use std::{
    fs,
    io::{self, ErrorKind, IsTerminal},
    path::{Path, PathBuf},
};

/// What `keys list` prints when neither the agent nor the key folder holds a
/// key, before the folder's path.
const NO_KEYS_MESSAGE: &str = "no keys in the SSH agent, and no public key files in";

/// What `keys list` notes when the agent lists no keys but key files exist,
/// because a locked agent lists none.
const MAY_BE_LOCKED_NOTE: &str =
    "note: the SSH agent lists no keys; if it's locked, `sshepherd keys unlock` unlocks it";

/// What `keys remove` prints before the key it removed.
const REMOVED_PREFIX: &str = "removed";

/// What `keys remove --all` prints once the agent is empty.
const REMOVED_ALL_MESSAGE: &str = "removed every key from the SSH agent";

/// What `keys remove` adds after what it removed. The Windows agent stores
/// its keys in the registry, so a removed key is gone for good.
#[cfg(windows)]
const REMOVED_NOTE: &str = "; it won't come back when the agent restarts";

/// What `keys remove` adds after what it removed. Off Windows nothing is
/// added yet, because each OS plan words its own.
#[cfg(not(windows))]
const REMOVED_NOTE: &str = "";

/// What `keys lock` prints once the agent is locked.
const LOCKED_MESSAGE: &str = "locked the SSH agent; `sshepherd keys unlock` unlocks it";

/// What `keys unlock` prints once the agent is unlocked.
const UNLOCKED_MESSAGE: &str = "unlocked the SSH agent";

/// What `keys add` prints before a key the agent already holds.
const ALREADY_HELD_PREFIX: &str = "the SSH agent already holds";

/// What `keys add` prints before a key it added.
const ADDED_PREFIX: &str = "added";

/// What `keys add` adds after a key it added. The Windows agent stores its
/// keys in the registry, so it keeps them across restarts.
#[cfg(windows)]
const ADDED_NOTE: &str = "; the agent keeps it until `sshepherd keys remove` removes it";

/// What `keys add` adds after a key it added. Off Windows nothing is added
/// yet, because each OS plan words its own.
#[cfg(not(windows))]
const ADDED_NOTE: &str = "";

/// What `keys generate` prints before the key it made.
const CREATED_PREFIX: &str = "created";

/// What `keys generate` prints before the private key's path.
const PRIVATE_KEY_LABEL: &str = "private key, keep it secret:";

/// What `keys generate` prints before the public key's path.
const PUBLIC_KEY_LABEL: &str = "public key, give it to servers and sites such as GitHub:";

/// What `keys generate` and `keys add-new` print before the command that
/// adds the new key.
const NEXT_STEP_LABEL: &str = "next: run";

/// The command that adds a key, which `keys generate` gives as the next step,
/// followed by the new key's path.
const KEYS_ADD_COMMAND_LINE: &str = "sshepherd keys add";

/// How far `keys generate` indents the lines under the key it made.
const DETAIL_INDENT: &str = "  ";

/// The key types whose usual files `keys add` adds when no key is named, in
/// the order the definition of `keys add` lists them.
const STANDARD_KEY_TYPES: [KeyType; 3] = [KeyType::Ed25519, KeyType::Ecdsa, KeyType::Rsa];

/// The name the no-terminal error gives `keys add`.
const KEYS_ADD_NAME: &str = "keys add";

/// The name the no-terminal error gives `keys add-new`.
const KEYS_ADD_NEW_NAME: &str = "keys add-new";

/// The name the no-terminal error gives `keys generate`.
const KEYS_GENERATE_NAME: &str = "keys generate";

/// The name the no-terminal error gives `keys lock`.
const KEYS_LOCK_NAME: &str = "keys lock";

/// The name the no-terminal error gives `keys unlock`.
const KEYS_UNLOCK_NAME: &str = "keys unlock";

/// The `keys` subcommands.
#[derive(Debug, Subcommand)]
pub(crate) enum KeysCommand {
    /// List the key files in your .ssh folder and the keys the SSH agent
    /// holds, marking which keys are in the agent.
    List,
    /// Add a key to the SSH agent with your system's ssh-add, which asks for
    /// the key's passphrase if it has one. On Windows, the agent keeps the
    /// key, even across restarts, until `keys remove` removes it.
    Add {
        /// The key to add: one of its files, either the private key or its
        /// .pub, or, for a key in your .ssh folder, its fingerprint as `keys
        /// list` shows it. Without one, the standard key files in your .ssh
        /// folder that exist are added: id_ed25519, id_ecdsa and id_rsa.
        key: Option<KeyArgument>,
    },
    /// Remove a key from the SSH agent. Its key files are left alone.
    Remove {
        /// The key to remove: its fingerprint, as `keys list` shows it, or
        /// one of its files, either the private key or its .pub.
        #[arg(required_unless_present = "all", conflicts_with = "all")]
        key: Option<KeyArgument>,
        /// Remove every key the SSH agent holds. Removing everything always
        /// needs this flag, so it never happens by leaving out a key.
        #[arg(long)]
        all: bool,
    },
    /// Lock the SSH agent with a passphrase you choose. It keeps its keys,
    /// but lists none and signs nothing until `keys unlock` is given the same
    /// passphrase.
    Lock,
    /// Unlock the SSH agent with the passphrase it was locked with.
    Unlock,
    /// Make a new key pair with your system's ssh-keygen, which asks for a
    /// passphrase to protect the private key. No file is ever written over.
    /// The key is not added to the SSH agent; `keys add-new` makes one and
    /// adds it.
    Generate(NewKeyArguments),
    /// Make a new key pair, as `keys generate` does, then add it to the SSH
    /// agent, as `keys add` does. The agent must be running before anything
    /// is made. ssh-keygen asks for the new key's passphrase, then ssh-add
    /// asks for it again to add the key, because sshepherd never holds the
    /// passphrase itself.
    AddNew(NewKeyArguments),
}

impl KeysCommand {
    /// Carries out this subcommand against the agent `backend` manages.
    pub(crate) fn run<B>(&self, backend: &B) -> CliResult<()>
    where
        B: AgentBackend,
        CliError: From<B::Error>,
    {
        match self {
            Self::List => list(backend),
            Self::Add { key } => add(backend, key.as_ref()),
            Self::Remove { key, .. } => remove(backend, key.as_ref()),
            Self::Lock => lock(backend),
            Self::Unlock => unlock(backend),
            Self::Generate(arguments) => make_key(arguments, KEYS_GENERATE_NAME).map(|_| ()),
            Self::AddNew(arguments) => add_new(backend, arguments),
        }
    }
}

/// Adds `key` to the agent with the system's `ssh-add`. With no `key`, it
/// adds the standard key files in the `.ssh` folder that exist.
///
/// The agent must be running before anything else happens.
fn add<B>(backend: &B, key: Option<&KeyArgument>) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let endpoint = running_endpoint(backend.status()?)?;
    let ssh_folder = KeyFileScan::default_directory();
    let private_keys = match key {
        Some(key) => vec![key.private_key(ssh_folder.as_deref())?],
        None => standard_keys(ssh_folder.as_deref())?,
    };
    for private_key in &private_keys {
        add_key(&endpoint, private_key, KEYS_ADD_NAME)?;
    }
    Ok(())
}

/// The standard private key files in `ssh_folder` that exist, in the order
/// of [`STANDARD_KEY_TYPES`].
///
/// # Errors
///
/// Returns an error if the home folder, and so `ssh_folder`, is unknown, if
/// none of the files exists, or if whether one exists could not be checked.
pub(crate) fn standard_keys(ssh_folder: Option<&Path>) -> CliResult<Vec<PathBuf>> {
    let ssh_folder = ssh_folder.ok_or_else(CliError::key_folder_unknown)?;
    let mut found = Vec::new();
    for key_type in STANDARD_KEY_TYPES {
        let path = ssh_folder.join(key_type.default_file_name());
        if is_file(&path)? {
            found.push(path);
        }
    }
    if found.is_empty() {
        return Err(CliError::no_standard_keys(ssh_folder.to_path_buf()));
    }
    Ok(found)
}

/// Whether `path` is a file that exists.
fn is_file(path: &Path) -> CliResult<bool> {
    match fs::metadata(path) {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(source) if source.kind() == ErrorKind::NotFound => Ok(false),
        Err(source) => Err(CliError::key_path_check(path.to_path_buf(), source)),
    }
}

/// Adds the private key at `private_key` to the agent at `endpoint` with the
/// system's `ssh-add`, then prints it as `keys list` shows it.
///
/// A key the agent already holds is reported instead of added, so nobody
/// types a passphrase for nothing. `command` names the sshepherd command in
/// the error given when there is no terminal for `ssh-add` to ask at.
fn add_key(endpoint: &Endpoint, private_key: &Path, command: &'static str) -> CliResult<()> {
    let fingerprint = public_fingerprint(private_key)?;
    let before = AgentClient::connect(endpoint)?.list_keys()?;
    if let Some(held) = fingerprint
        .as_ref()
        .and_then(|fingerprint| before.iter().find(|held| held.fingerprint == *fingerprint))
    {
        println!("{ALREADY_HELD_PREFIX} {held}");
        return Ok(());
    }
    require_terminal(command)?;
    SshAdd::system()?
        .add(endpoint, private_key)
        .map_err(|source| match source {
            PlatformError::ProgramFailed { status, .. } => {
                CliError::ssh_add_failed(status, private_key.to_path_buf())
            }
            other => CliError::from(other),
        })?;
    // The agent's copy says how `keys list` shows the key. Without a `.pub`,
    // the new key is the one the agent did not hold before.
    let added = AgentClient::connect(endpoint)?
        .list_keys()?
        .into_iter()
        .find(|key| match &fingerprint {
            Some(fingerprint) => key.fingerprint == *fingerprint,
            None => !before
                .iter()
                .any(|held| held.fingerprint == key.fingerprint),
        });
    match added {
        Some(key) => println!("{ADDED_PREFIX} {key}{ADDED_NOTE}"),
        None => println!("{ADDED_PREFIX} {}{ADDED_NOTE}", private_key.display()),
    }
    Ok(())
}

/// The fingerprint of the key whose private key is at `private_key`, read
/// from the `.pub` beside it. A key with no `.pub` gives `None`, because
/// sshepherd never reads a private key.
fn public_fingerprint(private_key: &Path) -> CliResult<Option<KeyFingerprint>> {
    let public_key = PublicKeyFile::path_for(private_key);
    let exists = public_key
        .try_exists()
        .map_err(|source| CliError::key_path_check(public_key.clone(), source))?;
    if !exists {
        return Ok(None);
    }
    Ok(Some(PublicKeyFile::read(&public_key)?.fingerprint))
}

/// Removes `key` from the agent, or every key when `key` is `None`. Clap
/// allows `None` only together with `--all`.
///
/// The agent's keys are listed first, so a key it does not hold gets an error
/// that says so, instead of the agent's bare refusal.
fn remove<B>(backend: &B, key: Option<&KeyArgument>) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let mut client = running_client(backend)?;
    let Some(key) = key else {
        client.remove_all_keys()?;
        println!("{REMOVED_ALL_MESSAGE}{REMOVED_NOTE}");
        return Ok(());
    };
    let fingerprint = key.fingerprint()?;
    let held = client
        .list_keys()?
        .into_iter()
        .find(|held| held.fingerprint == fingerprint)
        .ok_or_else(|| CliError::key_not_in_agent(fingerprint))?;
    client.remove_key(&held.blob)?;
    println!("{REMOVED_PREFIX} {held}{REMOVED_NOTE}");
    Ok(())
}

/// Makes a new key pair as `arguments` ask with the system's `ssh-keygen`,
/// then prints the new key, where its two files are, and the command that
/// adds it to the agent.
///
/// Both files are checked for first, so an existing key is never written
/// over and `ssh-keygen` never has to ask about it. Then a terminal is
/// checked for, before the `.ssh` folder is made, so nothing is made when
/// `ssh-keygen` could not ask for a passphrase. `command` names the
/// sshepherd command in that error.
fn make_key(arguments: &NewKeyArguments, command: &'static str) -> CliResult<NewKeyPath> {
    let key_type = KeyType::from(arguments.key_type);
    let path = NewKeyPath::resolve(
        arguments.name.as_deref(),
        key_type,
        KeyFileScan::default_directory().as_deref(),
    )?;
    path.ensure_free()?;
    require_terminal(command)?;
    path.create_folder()?;
    SshKeygen::system()?.generate(key_type, path.private_key(), arguments.comment.as_deref())?;
    let public = PublicKeyFile::read(&path.public_key())?;
    // A key with no comment is shown without one, as `keys list` shows it.
    if public.comment.is_empty() {
        println!(
            "{CREATED_PREFIX} {} ({})",
            public.fingerprint, public.algorithm
        );
    } else {
        println!(
            "{CREATED_PREFIX} {} {} ({})",
            public.fingerprint, public.comment, public.algorithm
        );
    }
    println!(
        "{DETAIL_INDENT}{PRIVATE_KEY_LABEL} {}",
        path.private_key().display()
    );
    println!(
        "{DETAIL_INDENT}{PUBLIC_KEY_LABEL} {}",
        public.path.display()
    );
    println!(
        "{DETAIL_INDENT}{NEXT_STEP_LABEL} `{KEYS_ADD_COMMAND_LINE} {}`",
        path.private_key().display()
    );
    Ok(path)
}

/// Makes a new key pair as `arguments` ask, then adds it to the agent.
///
/// The agent must be running, and there must be a terminal, before anything
/// is made, so a key is never left unadded because the agent was off. If
/// adding still fails, the key stays on disk and the error gives the command
/// that adds it.
fn add_new<B>(backend: &B, arguments: &NewKeyArguments) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let endpoint = running_endpoint(backend.status()?)?;
    require_terminal(KEYS_ADD_NEW_NAME)?;
    let path = make_key(arguments, KEYS_ADD_NEW_NAME)?;
    add_key(&endpoint, path.private_key(), KEYS_ADD_NEW_NAME)
        .map_err(|source| CliError::key_made_not_added(path.private_key(), &source))
}

/// Asks for a new passphrase and locks the agent with it.
///
/// The agent is reached, and a terminal checked for, before the passphrase
/// is asked for, so nobody types a passphrase for an agent that is not
/// running, and the prompt never waits forever.
fn lock<B>(backend: &B) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let mut client = running_client(backend)?;
    require_terminal(KEYS_LOCK_NAME)?;
    let passphrase = Passphrase::prompt_new()?;
    match client.lock(passphrase.as_bytes()) {
        Ok(()) => {}
        Err(CoreError::AgentRefused { .. }) => return Err(CliError::lock_refused()),
        Err(error) if is_closed_without_reply(&error) => {
            return Err(CliError::locking_unsupported());
        }
        Err(other) => return Err(<CliError as From<CoreError>>::from(other)),
    }
    println!("{LOCKED_MESSAGE}");
    Ok(())
}

/// Asks for the passphrase the agent was locked with and unlocks it.
///
/// The agent is reached, and a terminal checked for, before the passphrase
/// is asked for, as in [`lock`].
fn unlock<B>(backend: &B) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let mut client = running_client(backend)?;
    require_terminal(KEYS_UNLOCK_NAME)?;
    let passphrase = Passphrase::prompt_existing()?;
    match client.unlock(passphrase.as_bytes()) {
        Ok(()) => {}
        Err(CoreError::AgentRefused { .. }) => return Err(CliError::unlock_refused()),
        Err(error) if is_closed_without_reply(&error) => {
            return Err(CliError::locking_unsupported());
        }
        Err(other) => return Err(<CliError as From<CoreError>>::from(other)),
    }
    println!("{UNLOCKED_MESSAGE}");
    Ok(())
}

/// Whether the agent closed the connection instead of replying. The Windows
/// agent does this for a lock or unlock request, because it has no handler
/// for either.
pub(crate) fn is_closed_without_reply(error: &CoreError) -> bool {
    matches!(
        error,
        CoreError::AgentReceive { source, .. } if matches!(
            source.kind(),
            ErrorKind::UnexpectedEof
                | ErrorKind::BrokenPipe
                | ErrorKind::ConnectionReset
                | ErrorKind::ConnectionAborted
        )
    )
}

/// Fails at once when standard input is not a terminal, because a prompt
/// there would wait forever. `command` names the sshepherd command in the
/// error, such as `keys lock`. The error records the caller's location, so it
/// names the command's own check.
#[track_caller]
fn require_terminal(command: &'static str) -> CliResult<()> {
    if io::stdin().is_terminal() {
        Ok(())
    } else {
        Err(CliError::no_terminal(command))
    }
}

/// A connection to the running agent, or an error naming the command that
/// gets it running.
fn running_client<B>(backend: &B) -> CliResult<AgentClient<AgentStream>>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let endpoint = running_endpoint(backend.status()?)?;
    Ok(AgentClient::connect(&endpoint)?)
}

/// Prints every key file and every key the agent holds.
///
/// A missing home folder, unreadable `.pub` files and an agent that is not
/// running are reported on standard error after the list, rather than
/// stopping it, because the rest of the list is still worth showing. So is
/// a running agent that lists no keys while key files exist, since a locked
/// agent lists none.
fn list<B>(backend: &B) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let directory = KeyFileScan::default_directory();
    let scan = match &directory {
        Some(directory) => KeyFileScan::of(directory)?,
        None => KeyFileScan::default(),
    };
    let (agent_keys, agent_note) = match agent_keys(backend)? {
        Ok(keys) => (keys, None),
        Err(note) => (Vec::new(), Some(note)),
    };

    let rows = key_rows(&scan.files, &agent_keys);
    for row in &rows {
        println!("{row}");
    }
    if rows.is_empty()
        && let Some(directory) = &directory
    {
        println!("{NO_KEYS_MESSAGE} {}", directory.display());
    }

    if directory.is_none() {
        eprintln!("{}", CliError::home_unknown());
    }
    for problem in &scan.problems {
        eprintln!("{problem}");
    }
    match agent_note {
        Some(note) => eprintln!("{note}"),
        None if agent_keys.is_empty() && !scan.files.is_empty() => {
            eprintln!("{MAY_BE_LOCKED_NOTE}");
        }
        None => {}
    }
    Ok(())
}

/// The keys the agent holds. The outer error is a failure to talk to a
/// running agent. The inner one says why there is no running agent to ask,
/// which `list` shows as a note.
fn agent_keys<B>(backend: &B) -> CliResult<Result<Vec<AgentKey>, CliError>>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    match running_endpoint(backend.status()?) {
        Ok(endpoint) => Ok(Ok(AgentClient::connect(&endpoint)?.list_keys()?)),
        Err(note) => Ok(Err(note)),
    }
}

/// Where to reach the agent, or an error naming the command that gets it
/// running.
fn running_endpoint(status: AgentStatus) -> CliResult<Endpoint> {
    match status {
        AgentStatus::Installed {
            state: AgentState::Running(endpoint),
            ..
        } => Ok(endpoint),
        AgentStatus::Installed {
            startup: StartupType::Disabled,
            ..
        } => Err(CliError::agent_disabled()),
        AgentStatus::Installed { state, .. } => Err(CliError::agent_not_running(state)),
        // `AgentStatus` may gain variants, and every other one means there is
        // no agent to talk to.
        _ => Err(CliError::agent_not_installed()),
    }
}
