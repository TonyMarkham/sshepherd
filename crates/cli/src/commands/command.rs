#[cfg(windows)]
use crate::commands::{config_command::config, env_command::env, setup_command::setup};
use crate::{
    commands::{
        autostart_state::AutostartState, env_arguments::EnvArguments, invocation::Invocation,
        keys_command::KeysCommand, setup_arguments::SetupArguments,
    },
    error::{Error as CliError, Result as CliResult},
};

use sshepherd_core::{AgentBackend, AgentState, AgentStatus, StartupType};
#[cfg(windows)]
use sshepherd_core::{AgentKind, DetectedAgent};
#[cfg(windows)]
use sshepherd_platform::INSTALL_HINT;

use clap::Subcommand;
use std::process::ExitCode;

/// What `status` prints before the step that makes an unusable agent usable.
const NEXT_STEP_PREFIX: &str = "next:";

/// The step `status` gives for a disabled agent. It names the same command as
/// the fix in [`CliError::AgentDisabled`].
const ENABLE_STEP: &str = "run `sshepherd enable --elevate`";

/// The step `status` gives for an agent that is installed and enabled but
/// not running.
const START_STEP: &str = "run `sshepherd start`";

/// The step `status` gives for an agent that is not installed: on Windows,
/// how to install it.
#[cfg(windows)]
const INSTALL_STEP: Option<&str> = Some(INSTALL_HINT);

/// The step `status` gives for an agent that is not installed. Off Windows
/// there is none yet, because each OS plan words its own.
#[cfg(not(windows))]
const INSTALL_STEP: Option<&str> = None;

/// What `status` prints before each agent it found besides the one
/// sshepherd manages.
#[cfg(windows)]
const ALSO_FOUND_PREFIX: &str = "also found:";

/// What `status` prints before the agent `ssh` uses.
#[cfg(windows)]
const SSH_USES_PREFIX: &str = "ssh uses:";

/// What `status` warns, before the agent's name, when `ssh` uses an agent
/// sshepherd doesn't manage.
#[cfg(windows)]
const OTHER_AGENT_WARNING_PREFIX: &str = "warning: ssh uses";

/// What `status` warns after the agent's name, when `ssh` uses an agent
/// sshepherd doesn't manage.
#[cfg(windows)]
const OTHER_AGENT_WARNING_SUFFIX: &str = ", not the agent sshepherd manages";

/// The name `status` gives the Windows agent service.
#[cfg(windows)]
const NATIVE_NAME: &str = "the Windows ssh-agent service";

/// The name `status` gives 1Password's agent.
#[cfg(windows)]
const ONE_PASSWORD_NAME: &str = "1Password";

/// The name `status` gives Bitwarden's agent.
#[cfg(windows)]
const BITWARDEN_NAME: &str = "Bitwarden";

/// The name `status` gives Pageant.
#[cfg(windows)]
const PAGEANT_NAME: &str = "Pageant";

/// The name `status` gives `gpg-agent`.
#[cfg(windows)]
const GPG_AGENT_NAME: &str = "gpg-agent";

/// The name `status` gives GNOME Keyring's agent.
#[cfg(windows)]
const GNOME_KEYRING_NAME: &str = "gnome-keyring";

/// The name `status` gives Git for Windows' agent.
#[cfg(windows)]
const GIT_FOR_WINDOWS_NAME: &str = "Git for Windows' ssh-agent";

/// The name `status` gives an agent whose program it couldn't name.
#[cfg(windows)]
const UNKNOWN_PROGRAM_NAME: &str = "an unknown program";

/// What `start` prints, before the endpoint, when the agent was already
/// running.
const ALREADY_RUNNING_PREFIX: &str = "the SSH agent is already running at";

/// What `start` prints, before the endpoint, once it has started the agent.
const STARTED_PREFIX: &str = "started the SSH agent at";

/// What `start` notes, on standard error, when `ssh` looks for its agent
/// somewhere else.
const SSH_MISSES_AGENT_NOTE: &str = "note: ssh won't find this agent yet; run `sshepherd config`";

/// What `sudo-env` prints on Windows, where it has nothing to do.
#[cfg(windows)]
const SUDO_ENV_NOT_NEEDED_MESSAGE: &str =
    "sudo-env isn't needed here: an elevated process uses the same SSH agent";

/// `setup`'s name, for the error that says it isn't built here.
#[cfg(not(windows))]
const SETUP_COMMAND: &str = "setup";

/// `config`'s name, for the error that says it isn't built here.
#[cfg(not(windows))]
const CONFIG_COMMAND: &str = "config";

/// `env`'s name, for the error that says it isn't built here.
#[cfg(not(windows))]
const ENV_COMMAND: &str = "env";

/// `sudo-env`'s name, for the error that says it isn't built here.
#[cfg(not(windows))]
const SUDO_ENV_COMMAND: &str = "sudo-env";

/// What `stop` prints when the agent was already stopped.
const ALREADY_STOPPED_MESSAGE: &str = "the SSH agent is already stopped";

/// What `stop` prints once it has stopped the agent, before
/// [`STOPPED_KEYS_NOTE`].
const STOPPED_MESSAGE: &str = "stopped the SSH agent";

/// What `stop` adds about the agent's keys. The Windows agent keeps them in
/// the registry, so they are back when it starts again.
#[cfg(windows)]
const STOPPED_KEYS_NOTE: &str = "; its keys are kept, and come back when it starts";

/// What `stop` adds about the agent's keys. Off Windows nothing is added
/// yet, because each OS plan words its own.
#[cfg(not(windows))]
const STOPPED_KEYS_NOTE: &str = "";

/// What `enable` prints when the agent could already start.
const ALREADY_ENABLED_MESSAGE: &str = "the SSH agent is already enabled";

/// What `enable` prints once the agent may start.
const ENABLED_MESSAGE: &str = "enabled the SSH agent; `sshepherd start` starts it";

/// What `disable` prints when the agent could already not start.
const ALREADY_DISABLED_MESSAGE: &str = "the SSH agent is already disabled";

/// What `disable` prints once the agent can no longer start.
const DISABLED_MESSAGE: &str = "disabled the SSH agent";

/// What `disable` adds when the agent is still running, since disabling
/// does not stop it.
const STILL_RUNNING_NOTE: &str = "; it keeps running until `sshepherd stop` stops it";

/// What `autostart on` prints once it has turned autostart on.
const AUTOSTART_ON_MESSAGE: &str = "turned autostart on: the SSH agent now starts by itself";

/// What `autostart on` prints when autostart was already on.
const ALREADY_AUTOSTART_ON_MESSAGE: &str = "the SSH agent already starts by itself";

/// What `autostart off` prints once it has turned autostart off.
const AUTOSTART_OFF_MESSAGE: &str =
    "turned autostart off: the SSH agent now starts only when asked";

/// What `autostart off` prints when autostart was already off.
const ALREADY_AUTOSTART_OFF_MESSAGE: &str = "the SSH agent already starts only when asked";

/// The subcommands sshepherd understands so far.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Show whether the native SSH agent is installed and running, and its
    /// startup type: disabled, manual or automatic.
    Status,
    /// Start the native SSH agent and show where clients can reach it. The
    /// agent must be enabled.
    Start,
    /// Stop the native SSH agent.
    Stop,
    /// Let the native SSH agent start when asked. Does not start it, and keeps
    /// autostart as it is.
    Enable,
    /// Stop the native SSH agent from starting at all. An agent that is
    /// running keeps running until it is stopped.
    Disable,
    /// Turn starting the native SSH agent at login or boot on or off. The
    /// agent must be enabled.
    Autostart {
        /// Whether the agent starts at login or boot.
        state: AutostartState,
    },
    /// Work with SSH keys: the key files in your .ssh folder, and the keys the
    /// SSH agent holds.
    Keys {
        #[command(subcommand)]
        action: KeysCommand,
    },
    /// Set the machine up once so that day-to-day commands need no
    /// administrator rights. On Windows it enables the SSH agent, makes it
    /// start at boot, and lets you stop it without administrator rights. It
    /// lists the changes first, and asks for administrator rights only with
    /// --elevate; --dry-run lists them and needs no administrator rights.
    Setup(SetupArguments),
    /// Make ssh use the native SSH agent, by keeping a block of sshepherd's
    /// own in ~/.ssh/config. Only that block is ever changed; the rest of the
    /// file stays as you wrote it.
    Config {
        /// Show the block without writing it.
        #[arg(long)]
        dry_run: bool,
    },
    /// Print shell code that points SSH_AUTH_SOCK at the native SSH agent,
    /// when it points somewhere else. Run it with
    /// `eval "$(sshepherd env --shell bash)"` in bash, or
    /// `sshepherd env | Invoke-Expression` in PowerShell.
    Env(EnvArguments),
    /// Let sudo reach your SSH agent. Not needed on Windows, where an
    /// elevated process uses the same SSH agent.
    SudoEnv {
        /// Install the sudo setting rather than printing it.
        #[arg(long)]
        install: bool,
        /// Show what would change without changing it.
        #[arg(long)]
        dry_run: bool,
    },
}

impl Command {
    /// Whether this subcommand asks for administrator rights itself, once it
    /// has listed what it will change, rather than having `main` relaunch it
    /// elevated before it runs.
    pub(crate) const fn relaunches_itself(&self) -> bool {
        matches!(self, Self::Setup(_))
    }

    /// Carries out this subcommand against `backend`, and gives the exit
    /// code. `invocation` says how sshepherd was started, for `setup`, which
    /// relaunches itself.
    pub(crate) fn run<B>(&self, backend: &B, invocation: &Invocation) -> CliResult<ExitCode>
    where
        B: AgentBackend,
        CliError: From<B::Error>,
    {
        match self {
            Self::Status => status(backend),
            Self::Start => start(backend),
            Self::Stop => stop(backend),
            Self::Enable => enable(backend),
            Self::Disable => disable(backend),
            Self::Autostart { state } => autostart(backend, *state),
            Self::Keys { action } => action.run(backend),
            #[cfg(windows)]
            Self::Setup(arguments) => return setup(backend, arguments, invocation),
            #[cfg(windows)]
            Self::Config { dry_run } => config(backend, *dry_run),
            #[cfg(windows)]
            Self::Env(arguments) => env(backend, arguments),
            Self::SudoEnv { install, dry_run } => sudo_env(*install, *dry_run),
            #[cfg(not(windows))]
            Self::Setup(_) => {
                // Only `setup` reads the invocation, and it isn't built here.
                let _ = invocation;
                Err(CliError::not_built_here(SETUP_COMMAND))
            }
            #[cfg(not(windows))]
            Self::Config { .. } => Err(CliError::not_built_here(CONFIG_COMMAND)),
            #[cfg(not(windows))]
            Self::Env(_) => Err(CliError::not_built_here(ENV_COMMAND)),
        }
        .map(|()| ExitCode::SUCCESS)
    }
}

/// Prints what `sudo-env` says.
fn sudo_env(install: bool, dry_run: bool) -> CliResult<()> {
    println!("{}", sudo_env_line(install, dry_run)?);
    Ok(())
}

/// What `sudo-env` says on Windows, whatever its flags ask for: that it
/// isn't needed.
#[cfg(windows)]
pub(crate) fn sudo_env_line(_install: bool, _dry_run: bool) -> CliResult<&'static str> {
    Ok(SUDO_ENV_NOT_NEEDED_MESSAGE)
}

/// `sudo-env` isn't built off Windows yet.
#[cfg(not(windows))]
pub(crate) fn sudo_env_line(_install: bool, _dry_run: bool) -> CliResult<&'static str> {
    Err(CliError::not_built_here(SUDO_ENV_COMMAND))
}

/// Prints the agent's status and, when it isn't usable, the step that makes
/// it usable.
fn status<B>(backend: &B) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let status = backend.status()?;
    println!("{status}");
    #[cfg(windows)]
    show_agents(&backend.detect());
    if let Some(step) = next_step(&status) {
        println!("{NEXT_STEP_PREFIX} {step}");
    }
    Ok(())
}

/// Prints every agent found besides the one sshepherd manages, then the
/// agent `ssh` uses, with a warning when sshepherd doesn't manage it. When
/// nothing answers where `ssh` looks, there is no agent to name, and the
/// next step `status` gives says what to do.
#[cfg(windows)]
fn show_agents(agents: &[DetectedAgent]) {
    for agent in agents
        .iter()
        .filter(|agent| agent.kind != AgentKind::Native)
    {
        println!(
            "{ALSO_FOUND_PREFIX} {} at {}",
            agent_name(agent),
            agent.endpoint
        );
    }
    let Some(used) = agents.iter().find(|agent| agent.used_by_ssh) else {
        return;
    };
    println!(
        "{SSH_USES_PREFIX} {} at {}",
        agent_name(used),
        used.endpoint
    );
    if used.kind != AgentKind::Native {
        eprintln!(
            "{OTHER_AGENT_WARNING_PREFIX} {}{OTHER_AGENT_WARNING_SUFFIX}",
            agent_name(used)
        );
    }
}

/// The name `status` gives `agent`: its kind's name, or for a program no
/// kind names, its file name.
#[cfg(windows)]
pub(crate) fn agent_name(agent: &DetectedAgent) -> &str {
    match agent.kind {
        AgentKind::Native => NATIVE_NAME,
        AgentKind::OnePassword => ONE_PASSWORD_NAME,
        AgentKind::Bitwarden => BITWARDEN_NAME,
        AgentKind::Pageant => PAGEANT_NAME,
        AgentKind::GpgAgent => GPG_AGENT_NAME,
        AgentKind::GnomeKeyring => GNOME_KEYRING_NAME,
        AgentKind::GitForWindows => GIT_FOR_WINDOWS_NAME,
        // `AgentKind` may gain kinds, and an unnamed one is shown by its
        // program, as `Other` is.
        _ => agent.program.as_deref().unwrap_or(UNKNOWN_PROGRAM_NAME),
    }
}

/// The step that makes the agent usable, or `None` when it is running.
pub(crate) fn next_step(status: &AgentStatus) -> Option<&'static str> {
    match status {
        AgentStatus::Installed {
            state: AgentState::Running(_),
            ..
        } => None,
        AgentStatus::Installed {
            startup: StartupType::Disabled,
            ..
        } => Some(ENABLE_STEP),
        AgentStatus::Installed { .. } => Some(START_STEP),
        // `AgentStatus` may gain variants, and every other one means there is
        // no agent installed.
        _ => INSTALL_STEP,
    }
}

/// Starts the agent, unless it is already running, and prints where it is,
/// with a note when `ssh` looks for its agent somewhere else.
fn start<B>(backend: &B) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let (line, note) = start_report(backend)?;
    println!("{line}");
    if let Some(note) = note {
        eprintln!("{note}");
    }
    Ok(())
}

/// Starts the agent, unless it is already running, and returns what `start`
/// says, for the caller to print where it belongs: the line that says where
/// the agent is, and the note when `ssh` won't find it. The note follows
/// either line, because `ssh` misses an agent that was already running just
/// as it misses one that was just started.
pub(crate) fn start_report<B>(backend: &B) -> CliResult<(String, Option<&'static str>)>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let line = start_agent(backend)?;
    Ok((line, ssh_note(backend)))
}

/// Starts the agent, unless it is already running, and returns the line that
/// says where it is.
fn start_agent<B>(backend: &B) -> CliResult<String>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let (state, startup) = installed(backend.status()?)?;
    if let AgentState::Running(endpoint) = state {
        return Ok(format!("{ALREADY_RUNNING_PREFIX} {endpoint}"));
    }
    if startup == StartupType::Disabled {
        return Err(CliError::agent_disabled());
    }
    let endpoint = backend.start()?;
    Ok(format!("{STARTED_PREFIX} {endpoint}"))
}

/// The note `start` adds when `ssh` won't find the agent, or `None` when it
/// will. A failure to work out where `ssh` looks gives no note, because it
/// doesn't make the start fail.
pub(crate) fn ssh_note<B>(backend: &B) -> Option<&'static str>
where
    B: AgentBackend,
{
    matches!(backend.ssh_finds_agent(), Ok(false)).then_some(SSH_MISSES_AGENT_NOTE)
}

/// Stops the agent, unless it is already stopped, and says what happened to
/// its keys.
fn stop<B>(backend: &B) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let (state, _) = installed(backend.status()?)?;
    if state == AgentState::Stopped {
        println!("{ALREADY_STOPPED_MESSAGE}");
        return Ok(());
    }
    backend.stop()?;
    println!("{STOPPED_MESSAGE}{STOPPED_KEYS_NOTE}");
    Ok(())
}

/// Lets the agent start, unless it already may.
fn enable<B>(backend: &B) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let (_, startup) = installed(backend.status()?)?;
    if startup != StartupType::Disabled {
        println!("{ALREADY_ENABLED_MESSAGE}");
        return Ok(());
    }
    backend.enable()?;
    println!("{ENABLED_MESSAGE}");
    Ok(())
}

/// Stops the agent from starting, unless it already can't, and says when it
/// is still running.
fn disable<B>(backend: &B) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let (state, startup) = installed(backend.status()?)?;
    let message = if startup == StartupType::Disabled {
        ALREADY_DISABLED_MESSAGE
    } else {
        backend.disable()?;
        DISABLED_MESSAGE
    };
    if matches!(state, AgentState::Running(_)) {
        println!("{message}{STILL_RUNNING_NOTE}");
    } else {
        println!("{message}");
    }
    Ok(())
}

/// Sets whether the agent starts by itself, unless it is already set that
/// way. A disabled agent is refused, because enabling it is `enable`'s job.
fn autostart<B>(backend: &B, state: AutostartState) -> CliResult<()>
where
    B: AgentBackend,
    CliError: From<B::Error>,
{
    let (_, startup) = installed(backend.status()?)?;
    if startup == StartupType::Disabled {
        return Err(CliError::agent_disabled());
    }
    let message = match state {
        AutostartState::On if startup == StartupType::Automatic => ALREADY_AUTOSTART_ON_MESSAGE,
        AutostartState::Off if startup == StartupType::Manual => ALREADY_AUTOSTART_OFF_MESSAGE,
        AutostartState::On => {
            backend.set_autostart(true)?;
            AUTOSTART_ON_MESSAGE
        }
        AutostartState::Off => {
            backend.set_autostart(false)?;
            AUTOSTART_OFF_MESSAGE
        }
    };
    println!("{message}");
    Ok(())
}

/// The state and startup type of an installed agent, or the error that says
/// it is not installed.
fn installed(status: AgentStatus) -> CliResult<(AgentState, StartupType)> {
    match status {
        AgentStatus::Installed { state, startup } => Ok((state, startup)),
        // `AgentStatus` may gain variants, and every other one means there is
        // no agent installed.
        _ => Err(CliError::agent_not_installed()),
    }
}
