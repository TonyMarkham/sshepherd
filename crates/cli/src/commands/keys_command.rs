use crate::{
    commands::{
        key_argument::KeyArgument, key_row::key_rows, new_key_arguments::NewKeyArguments,
        new_key_path::NewKeyPath, passphrase::Passphrase,
    },
    error::{Error as CliError, Result as CliResult},
};

use sshepherd_core::{
    AgentBackend, AgentClient, AgentKey, AgentState, AgentStatus, AgentStream, Endpoint,
    Error as CoreError, KeyFileScan, KeyType, PublicKeyFile, StartupType,
};
use sshepherd_platform::{SshAdd, SshKeygen};

use clap::Subcommand;
use std::path::Path;

/// What `keys list` prints when neither the agent nor the key folder holds a
/// key, before the folder's path.
const NO_KEYS_MESSAGE: &str = "no keys in the SSH agent, and no public key files in";

/// What `keys remove` prints before the key it removed.
const REMOVED_PREFIX: &str = "removed";

/// What `keys remove --all` prints once the agent is empty.
const REMOVED_ALL_MESSAGE: &str = "removed every key from the SSH agent";

/// What `keys lock` prints once the agent is locked.
const LOCKED_MESSAGE: &str = "locked the SSH agent; `sshepherd keys unlock` unlocks it";

/// What `keys unlock` prints once the agent is unlocked.
const UNLOCKED_MESSAGE: &str = "unlocked the SSH agent";

/// What `keys add` prints before a key the agent already holds.
const ALREADY_HELD_PREFIX: &str = "the SSH agent already holds";

/// What `keys generate` prints before the key it made.
const CREATED_PREFIX: &str = "created";

/// What `keys generate` prints before the private key's path.
const PRIVATE_KEY_LABEL: &str = "private key, keep it secret:";

/// What `keys generate` prints before the public key's path.
const PUBLIC_KEY_LABEL: &str = "public key, give it to servers and sites such as GitHub:";

/// How far `keys generate` indents the lines under the key it made.
const DETAIL_INDENT: &str = "  ";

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
        /// list` shows it.
        key: KeyArgument,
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
    /// asks for it again to add the key.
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
            Self::List => list(backend)?,
            Self::Add { key } => add(backend, key)?,
            Self::Remove { key, .. } => remove(backend, key.as_ref())?,
            Self::Lock => lock(backend)?,
            Self::Unlock => unlock(backend)?,
            Self::Generate(arguments) => {
                make_key(arguments)?;
            }
            Self::AddNew(arguments) => add_new(backend, arguments)?,
        }
        Ok(())
    }
}

/// Adds `key` to the agent with the system's `ssh-add`.
///
/// The agent must be running before anything else happens. A key it already
/// holds is reported instead of added, so nobody types a passphrase for
/// nothing.
fn add<B>(backend: &B, key: &KeyArgument) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let endpoint = running_endpoint(backend.status()?)?;
    let private_key = key.private_key(KeyFileScan::default_directory().as_deref())?;
    if let Some(held) = held_key(&endpoint, &private_key)? {
        println!("{ALREADY_HELD_PREFIX} {held}");
        return Ok(());
    }
    SshAdd::system()?.add(&endpoint, &private_key)?;
    Ok(())
}

/// The agent's copy of the key whose private key is at `private_key`, if the
/// agent at `endpoint` holds it. A key with no `.pub` beside it cannot be
/// matched without reading the private key, so it gives `None`.
fn held_key(endpoint: &Endpoint, private_key: &Path) -> CliResult<Option<AgentKey>> {
    let public_key = PublicKeyFile::path_for(private_key);
    let exists = public_key
        .try_exists()
        .map_err(|source| CliError::key_path_check(public_key.clone(), source))?;
    if !exists {
        return Ok(None);
    }
    let fingerprint = PublicKeyFile::read(&public_key)?.fingerprint;
    Ok(AgentClient::connect(endpoint)?
        .list_keys()?
        .into_iter()
        .find(|held| held.fingerprint == fingerprint))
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
        println!("{REMOVED_ALL_MESSAGE}");
        return Ok(());
    };
    let fingerprint = key.fingerprint()?;
    let held = client
        .list_keys()?
        .into_iter()
        .find(|held| held.fingerprint == fingerprint)
        .ok_or_else(|| CliError::key_not_in_agent(fingerprint))?;
    client.remove_key(&held.blob)?;
    println!("{REMOVED_PREFIX} {held}");
    Ok(())
}

/// Makes a new key pair as `arguments` ask with the system's `ssh-keygen`,
/// then prints where its two files are.
///
/// Both files are checked for first, so an existing key is never written
/// over and `ssh-keygen` never has to ask about it.
fn make_key(arguments: &NewKeyArguments) -> CliResult<NewKeyPath> {
    let key_type = KeyType::from(arguments.key_type);
    let path = NewKeyPath::resolve(
        arguments.name.as_deref(),
        key_type,
        KeyFileScan::default_directory().as_deref(),
    )?;
    path.ensure_free()?;
    path.create_folder()?;
    SshKeygen::system()?.generate(key_type, path.private_key(), arguments.comment.as_deref())?;
    let public = PublicKeyFile::read(&path.public_key())?;
    println!(
        "{CREATED_PREFIX} {} {} ({})",
        public.fingerprint, public.comment, public.algorithm
    );
    println!(
        "{DETAIL_INDENT}{PRIVATE_KEY_LABEL} {}",
        path.private_key().display()
    );
    println!(
        "{DETAIL_INDENT}{PUBLIC_KEY_LABEL} {}",
        public.path.display()
    );
    Ok(path)
}

/// Makes a new key pair as `arguments` ask, then adds it to the agent.
///
/// The agent must be running before anything is made, so a key is never
/// left unadded because the agent was off. If adding still fails, the key
/// stays on disk and the error gives the command that adds it.
fn add_new<B>(backend: &B, arguments: &NewKeyArguments) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let endpoint = running_endpoint(backend.status()?)?;
    let path = make_key(arguments)?;
    SshAdd::system()
        .and_then(|ssh_add| ssh_add.add(&endpoint, path.private_key()))
        .map_err(|source| CliError::key_made_not_added(path.private_key(), &source))
}

/// Asks for a new passphrase and locks the agent with it.
///
/// The agent is reached before the passphrase is asked for, so nobody types a
/// passphrase for an agent that is not running.
fn lock<B>(backend: &B) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let mut client = running_client(backend)?;
    let passphrase = Passphrase::prompt_new()?;
    match client.lock(passphrase.as_bytes()) {
        Ok(()) => {}
        Err(CoreError::AgentRefused { .. }) => return Err(CliError::lock_refused()),
        Err(other) => return Err(<CliError as From<CoreError>>::from(other)),
    }
    println!("{LOCKED_MESSAGE}");
    Ok(())
}

/// Asks for the passphrase the agent was locked with and unlocks it.
///
/// The agent is reached before the passphrase is asked for, as in [`lock`].
fn unlock<B>(backend: &B) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let mut client = running_client(backend)?;
    let passphrase = Passphrase::prompt_existing()?;
    match client.unlock(passphrase.as_bytes()) {
        Ok(()) => {}
        Err(CoreError::AgentRefused { .. }) => return Err(CliError::unlock_refused()),
        Err(other) => return Err(<CliError as From<CoreError>>::from(other)),
    }
    println!("{UNLOCKED_MESSAGE}");
    Ok(())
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
/// stopping it, because the rest of the list is still worth showing.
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
    if let Some(note) = agent_note {
        eprintln!("{note}");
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
