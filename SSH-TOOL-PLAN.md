# sshepherd: plan

sshepherd is a Rust library and CLI that detects, starts, stops, configures and manages the SSH agent on Windows, Linux and macOS. It installs with `cargo install sshepherd`.

This plan is the one place that holds everything needed to build sshepherd and keep building it:
- what it is and why
- how each OS behaves
- how it's built, and the decisions behind it
- what exists, what's been verified, and what's left

Every change keeps every section of it true.

## Goal and audience

sshepherd is for people who are new to SSH. The native agent is hard to find and start on every OS, and it's off by default on Windows. sshepherd makes getting an agent running and keys into it one command each.

- **Every error names the next command to run.** For example: "the SSH agent is disabled; run `sshepherd enable --elevate` first".
- **Nothing hard to undo happens without the user asking for it.**

## Feasibility

It's feasible, and Rust suits it well. Most of the work isn't the agent protocol. It's that each OS has its own idea of what "the ssh-agent" is and how a shell finds it.

## Design

**Design A, now: manage each platform's own agent.** sshepherd finds the agent, starts and stops it, enables it, sets it to start automatically, and adds, lists, removes and locks its keys. This is lower risk, because sshepherd never holds a private key. Making and adding keys go through the platform's own `ssh-keygen` and `ssh-add`.

**Design B, later: an optional bridge.** Our own agent, built on `ssh-agent-lib`, or a relay. It gives the same behaviour everywhere, and one process could serve the Windows named pipe, Git for Windows' MSYS socket and WSL. The cost is security-sensitive code: zeroizing memory, `mlock`, confirmation prompts and access control on the socket or pipe. So it comes last, as an optional "bridge" mode, mainly for Windows.

Rules every command follows:

- **Per-user by default.** Only the commands that need admin rights ask for them, and only when they're run.
- **Errors name the next step.**
- **Check before acting.** Key commands confirm the agent is running before they do anything.
- **Never write over a file.** Never touch key files when removing keys from the agent.
- **Never handle a password or private key.** UAC, sudo, `ssh-keygen` and `ssh-add` ask for those. The one exception is the passphrase for `keys lock`/`unlock`: it's part of the agent protocol, so sshepherd reads it from the terminal without showing it and wipes it from memory after use.

## How each OS handles the agent

| | Linux | macOS | Windows |
|---|---|---|---|
| **Transport** | Unix socket | Unix socket | Named pipe `\\.\pipe\openssh-ssh-agent` |
| **Who runs it** | Varies: `eval $(ssh-agent)`, a systemd user unit, gnome-keyring/gcr, KDE, gpg-agent, 1Password… | launchd starts one per user on demand | The Windows service `ssh-agent` ("OpenSSH Authentication Agent"), disabled by default |
| **How clients find it** | `SSH_AUTH_SOCK` | `SSH_AUTH_SOCK`, set by launchd | The fixed pipe name, or a pipe named in `SSH_AUTH_SOCK`. Checked: with `SSH_AUTH_SOCK` naming a pipe that doesn't exist, the Windows `ssh-add -l` fails; naming the real pipe, it works |
| **Start/stop** | Spawn a process, or `systemctl --user` | `launchctl` | The Service Control Manager. Starting needs no admin; stopping and changing the startup type do |
| **Key lifetime** | Lost when the agent stops | Lost when the agent stops, unless kept in Keychain (`--apple-use-keychain`) | Kept across reboots, stored DPAPI-encrypted in the registry |
| **Making keys** | `ssh-keygen` from the distribution's OpenSSH client package, on the `PATH` | `ssh-keygen`, shipped with macOS, on the `PATH` | `ssh-keygen.exe` in `%SystemRoot%\System32\OpenSSH`, from the OpenSSH Client optional feature. Git for Windows puts another copy on the `PATH` |
| **Key file permissions** | `~/.ssh` mode 0700, private key 0600. `ssh-keygen` sets the key's mode, and `ssh` refuses a private key others can read | Same as Linux | NTFS permissions instead of modes. `ssh` refuses a private key other users can read, and the System32 `ssh-keygen` sets the permissions it checks |
| **Adding keys** | `ssh-add`, which finds the agent through `SSH_AUTH_SOCK` | `ssh-add`. Apple's copy can also keep the passphrase in Keychain | `ssh-add.exe` in `%SystemRoot%\System32\OpenSSH`. Git for Windows' MSYS `ssh-add` can't reach the Windows agent |

sshepherd runs each platform's own `ssh-keygen` and `ssh-add`. On Windows it runs the System32 copies by full path, so Git for Windows' copies are never used.

## The hard parts

1. **Environment variables.** A child process can't set its parent shell's environment. There are two ways round it:
   - Print shell code for `eval "$(sshepherd env)"`, as `ssh-agent` itself does.
   - Skip the variable and write `IdentityAgent /path/to/sock` into `~/.ssh/config`.

   The config entry works for every `ssh` run, whatever the shell, so it's the main route.
2. **Windows has several agents.** Win32-OpenSSH uses a named pipe. Git for Windows' MSYS `ssh` expects its own emulated Unix socket. Pageant has its own protocol. WSL can't see the named pipe without a relay such as npiperelay. Bridging them is design B.
3. **Other agents already running.** gnome-keyring, gpg-agent with `enable-ssh-support`, 1Password and Bitwarden all claim `SSH_AUTH_SOCK`. sshepherd should detect them and report the conflict.
4. **Admin rights on Windows.** Enabling, disabling and changing autostart need elevation. So does stopping the service, until `setup` changes its permissions. Starting it doesn't.
5. **Different meanings.** Keys survive a reboot on Windows but not on Linux, so "stop" and "clear" mean different things on each. The CLI shows that difference rather than hiding it.

## Decisions

| Decision | Why |
|---|---|
| Design A first, design B later and optional | Managing the native agent means sshepherd never holds private keys. An agent of our own is security-sensitive code |
| The trait has `enable` and `disable`, not just `set_autostart` | A disabled Windows service can't be started at all, so `autostart` alone couldn't make the agent usable. Enabling (Disabled to Manual) is separate from autostart (Manual or Automatic) |
| `--elevate` is a visible global flag, not a hidden `__elevated` subcommand | The user chooses when to see a UAC prompt, and the same command line works with or without it. A hidden `--attach-console` flag carries the caller's process ID to the elevated copy |
| `windows-service` and `windows-sys`, not the `windows` crate | `windows-sys` is the thinner binding and covers every call needed. `windows-service` handles the service manager |
| Start types change through `ChangeServiceConfigW` directly | `windows-service`'s `change_config` rewrites the whole service configuration, including the executable path. Passing null and `SERVICE_NO_CHANGE` changes only the start type |
| Our own agent protocol client, not `ssh-agent-lib` | The client needs only a handful of messages, and owning it keeps the dependency tree small. `ssh-agent-lib` stays a candidate for design B |
| The system's `ssh-keygen` and `ssh-add`, not `ssh-key` | They read and decrypt private keys and set file permissions the way each platform's `ssh` expects, so sshepherd never parses or decrypts a private key |
| On Windows, OpenSSH programs are run by full path under `%SystemRoot%\System32\OpenSSH` | Git for Windows can put its own copies first on the `PATH`. Those can't reach the Windows agent, and don't set Windows file permissions the way the Windows `ssh` expects |
| `keys add` sets `SSH_AUTH_SOCK` to the endpoint it checked | The key goes to the agent sshepherd checked, even if the environment names another one |
| `keys add-new` asks for the passphrase twice (`ssh-keygen`, then `ssh-add`) | Asking once would mean sshepherd holding the passphrase |
| `keys add-new` checks the agent is running before making anything | A key is never made and then left unadded because the agent was off |
| `keys remove` lists the agent's keys before removing one | A key the agent doesn't hold gets an error that says so, instead of the agent's bare refusal |
| Removing every key needs `--all` | Leaving out the key never removes everything by accident |
| `keys lock` asks twice and refuses an empty passphrase | A typing mistake can't lock the agent with a passphrase nobody knows, and an empty one locks out nobody |
| The lock passphrase lives in `zeroize` buffers, including the copy built to send it | Its memory is wiped after use |
| `keys generate` refuses if either file of the pair exists | No key is ever written over, and `ssh-keygen` never has to ask |
| `~/.ssh/config` is edited only inside a managed block between marker comments | No known Rust parser preserves the file's formatting, so the rest of the file is left alone |
| Forksmith-style errors in every crate | Each error records where it was raised, and keeps the upstream message |

## Architecture

### Crates

| Crate | Package | Holds |
|---|---|---|
| `crates/core` | `sshepherd-core` | The `AgentBackend` trait and the types it reports; the agent protocol client; key data: fingerprints, `.pub` files, the scan of `~/.ssh`, key types |
| `crates/platform` | `sshepherd-platform` | One backend per OS behind `cfg` gates, with `NativeBackend` naming the one for the target being built; the system's OpenSSH programs (`SshKeygen`, `SshAdd`) |
| `crates/cli` | `sshepherd` | The binary: argument parsing, commands, elevation, and errors that name the next step. The package is named `sshepherd` so that `cargo install sshepherd` installs it |

All three are MIT-licensed, with a description in each `Cargo.toml`. Versions, edition, licence and repository come from `[workspace.package]`.

### The backend trait and its types

```rust
pub trait AgentBackend {
    type Error: StdError;

    fn detect(&self) -> Vec<DetectedAgent>;            // every agent present: native, gnome-keyring, 1Password…
    fn status(&self) -> Result<AgentStatus, Self::Error>;
    fn start(&self) -> Result<Endpoint, Self::Error>;   // socket path or pipe name
    fn stop(&self) -> Result<(), Self::Error>;
    fn enable(&self) -> Result<(), Self::Error>;        // a disabled agent can't start at all
    fn disable(&self) -> Result<(), Self::Error>;
    fn set_autostart(&self, enabled: bool) -> Result<(), Self::Error>;
}
```

- `AgentStatus` is `NotInstalled`, or `Installed { state, startup }`. It shows as, for example, "running (automatic) at `\\.\pipe\openssh-ssh-agent`", "stopped (disabled)" or "not installed".
- `AgentState` is `Stopped`, `Starting`, `Stopping`, or `Running(Endpoint)`.
- `StartupType` is `Disabled`, `Manual` or `Automatic`.
- `Endpoint` is `UnixSocket(path)` or `NamedPipe(path)`. `Endpoint::path` gives the value `SSH_AUTH_SOCK` takes.
- `DetectedAgent` carries an `AgentKind`: `Native`, `GnomeKeyring`, `GpgAgent`, `OnePassword`, `Bitwarden` or `Pageant`.
- `Operation` names each backend operation in errors: status, start, stop, enable, disable and set autostart.

### Windows backend

`WindowsBackend` (`crates/platform/src/backend/windows_backend.rs`) drives the `ssh-agent` service through the Service Control Manager, and reports `\\.\pipe\openssh-ssh-agent` as its endpoint.

- **`status`:** reads the service's state and start type. A missing service is `NotInstalled`.
- **`start`:**
  - An agent that's already running counts as started.
  - A disabled service gives `ServiceDisabled`.
  - It then waits while the service is pending.
- **`stop`:** an agent that's already stopped counts as stopped. It then waits while the service is pending.
- **Waiting while pending** follows Microsoft's "Starting a Service" sample:
  - It polls every wait hint ÷ 10, kept between 1 and 10 seconds.
  - It gives up with `ServiceStalled` once the checkpoint hasn't moved for longer than the wait hint.
- **`enable`:** turns Disabled into Manual (`OnDemand`), and leaves Manual or Automatic alone.
- **`disable`:** sets Disabled. A running agent keeps running until stopped.
- **`set_autostart`:** switches between Automatic and Manual. It refuses a disabled service with `ServiceDisabled`.
- **Access denied** from any call becomes `AccessDenied { operation }`, which the CLI turns into a hint to add `--elevate`.
- **Service permissions (SDDL):** by default, Authenticated Users get start rights (RP) only. Stop (WP) and configuration (DC) need admin. `setup` will change that.

`LinuxBackend` and `MacosBackend` are stubs that return `NotImplemented`.

### Agent protocol client

`AgentClient` (`crates/core/src/protocol/agent_client.rs`) speaks the SSH agent protocol from the IETF draft draft-miller-ssh-agent, which OpenSSH implements.

- **Framing:** each message is a big-endian `u32` length, then a type byte, then the contents. Strings use RFC 4251 encoding: a `u32` length, then the bytes.
- **Messages used:**

  | Number | Message | Meaning |
  |---|---|---|
  | 5 | `SSH_AGENT_FAILURE` | The agent refused |
  | 6 | `SSH_AGENT_SUCCESS` | The agent did it |
  | 11 | `SSH_AGENTC_REQUEST_IDENTITIES` | List the keys |
  | 12 | `SSH_AGENT_IDENTITIES_ANSWER` | The list |
  | 18 | `SSH_AGENTC_REMOVE_IDENTITY` | Remove one key, named by its public key blob |
  | 19 | `SSH_AGENTC_REMOVE_ALL_IDENTITIES` | Remove every key |
  | 22 | `SSH_AGENTC_LOCK` | Lock, with a passphrase |
  | 23 | `SSH_AGENTC_UNLOCK` | Unlock, with the passphrase |

- **Reply limit:** a reply over 256 KiB is refused. That's OpenSSH's own `AGENT_MAX_LEN`, so no reply OpenSSH's agent sends is refused.
- **Malformed replies:** a reply that ends early, or a key count larger than the keys sent, gives `ReplyTruncated`. An unexpected message type gives `ReplyUnexpected`.
- **Connection (`AgentStream`):** the named pipe opened as a file on Windows, and a `UnixStream` elsewhere.

### Key data

- **Fingerprints (`KeyFingerprint`)** are what OpenSSH prints: `SHA256:` followed by the unpadded base64 of the SHA-256 of the public key blob. Parsing one checks the prefix, the base64, and the length of a SHA-256 hash.
- **`.pub` files (`PublicKeyFile`)** hold one line: the key type, the base64 key data, and an optional comment, which may contain spaces.
  - `path_for` maps either file of a pair to its `.pub`.
  - `private_key_path_for` maps either file to the private key.
- **The `~/.ssh` scan (`KeyFileScan`)** reads every `.pub` file in the folder. A missing folder gives an empty scan. A `.pub` that can't be read or parsed is reported as a problem without stopping the scan. The home folder comes from `std::env::home_dir`.
- **`KeyType`** is `Ed25519` (the default), `Rsa` or `Ecdsa`, each made at `ssh-keygen`'s default size. Each has its `ssh-keygen -t` name and its usual file name: `id_ed25519`, `id_rsa` or `id_ecdsa`.
- **A key named on the command line (`KeyArgument`)** is parsed as a fingerprint if it reads as one, and as a path otherwise.

### System OpenSSH programs

`SystemProgram` (`crates/platform/src/openssh/system_program.rs`) finds and runs one of the platform's OpenSSH programs:
- on Windows, `%SystemRoot%\System32\OpenSSH\<name>.exe`
- elsewhere, `<name>` on the `PATH`

It shares sshepherd's terminal, so the program asks its own questions.

- **`SshKeygen`** runs `ssh-keygen -t <type> -f <path> [-C <comment>]`.
- **`SshAdd`** runs `ssh-add <private key>`, with `SSH_AUTH_SOCK` set to the agent's endpoint.

Their errors:

| Error | When |
|---|---|
| `SystemRootUnknown` | `SystemRoot` isn't set (Windows only) |
| `ProgramMissing` | The program isn't installed. Says to install the OpenSSH client |
| `ProgramLaunch` | It couldn't be started |
| `ProgramFailed` | It stopped with a failure. Says the program's own message, above in the terminal, explains why |

### Errors

Every crate follows the same layout, after Forksmith:
- the enum in `error/mod.rs`, and the `Result` alias in `error/result.rs`
- one `pub(crate)`, `#[track_caller]` constructor per variant, recording an `ErrorLocation`
- a `#[source]` field for wrapped errors
- `From<UpstreamError>` impls that are `#[track_caller]` and keep the upstream message

Imports alias the types by crate: `Error as CoreError`, `Error as PlatformError`, `Result as CliResult`.

The CLI turns errors the user can fix with another command into errors that name it:

| From | Becomes |
|---|---|
| `ServiceDisabled` | "the SSH agent is disabled; run `sshepherd enable --elevate` first" |
| `AccessDenied { operation }` | "{operation} needs administrator rights; run it again with --elevate" |
| An agent that's stopped or starting | "the SSH agent is {state}; run `sshepherd start` first" |
| A key the agent doesn't hold | "the SSH agent does not hold {fingerprint}; `sshepherd keys list` shows the keys it does" |
| A missing private key | "there is no private key file at {path}; `sshepherd keys list` shows your key files" |
| A new key that couldn't be added | "the new key at {path} was made but not added to the SSH agent: {why}; `sshepherd keys add {path}` adds it" |

Any other backend or agent error keeps its message. `main` prints it with Display and exits with code 1.

### Elevation

**Windows** (`crates/cli/src/elevation/windows_elevation.rs`):
1. **Check:** `GetTokenInformation(TokenElevation)` on the process token. An elevated process runs the command directly.
2. **Relaunch:**
   - It calls `ShellExecuteExW` with the verb `runas`, which shows the UAC prompt.
   - Flags are `SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC`, and the window is `SW_HIDE`.
   - The child gets the same arguments, plus `--attach-console <caller's process ID>`.
   - Declining the prompt (`ERROR_CANCELLED`) gives "the administrator prompt was declined".
3. **Child's output:**
   - The elevated child calls `FreeConsole`, then `AttachConsole(parent)`.
   - It opens `CONOUT$` and points standard output and error at it with `SetStdHandle`.
   - Its output and errors appear in the window the command was typed in.
4. **Exit code:** the caller waits with `WaitForSingleObject`, then exits with the child's code from `GetExitCodeProcess`.

Windows 11's built-in `sudo` is off by default, so sshepherd doesn't depend on it.

**Linux and macOS** (planned):
- If `geteuid()` isn't root, rerun the same command as `sudo -- <sshepherd> <args>`.
- On Linux desktops, `pkexec` (polkit) gives a GUI prompt instead. On macOS, sudo is fine for a CLI. Apple's helper-tool APIs (`SMAppService`) are only worth it for a GUI app.

### Dependencies

| Crate | For |
|---|---|
| `windows-service` 0.8 | The Windows service manager |
| `windows-sys` 0.61 | Elevation, the console, and changing the service's start type |
| `sha2`, `base64ct` | Key fingerprints and key data |
| `clap` 4 | The CLI |
| `rpassword` 7.5 | Reading the lock passphrase without showing it |
| `zeroize` 1.9 | Wiping the passphrase from memory |
| `thiserror` 2, `error-location` | Errors |
| `tempfile` | Tests |

Every dependency is MIT or Apache-2.0 licensed.

Candidates for later milestones:

| Crate | For |
|---|---|
| `rustix` or `nix` | User IDs under sudo |
| `zbus` | D-Bus |
| `directories` or `dirs` | Per-user paths, if `std::env::home_dir` stops being enough |
| `ssh-agent-lib` | An agent of our own (design B) |
| `ssh-key`, `ssh-encoding` | Parsing keys in an agent of our own (design B) |
| `interprocess`, or tokio's named pipes | Local IPC for the bridge (design B) |

macOS (`launchctl`) and systemd (`systemctl --user`) will be driven as subprocesses.

## Commands

`<key>` is a fingerprint, as `keys list` prints it, or either file of a key pair.

| Command | Admin | Windows | Linux, macOS |
|---|---|---|---|
| `status` | No | Built | Milestone 3 |
| `start` | No | Built | Milestone 3 |
| `stop` | Yes, until `setup` | Built | Milestone 3 |
| `enable`, `disable` | Yes | Built | Milestone 3 |
| `autostart on\|off` | Yes | Built | Milestone 3 |
| `--elevate` (global flag) | Asks for it | Built | Milestone 4, using sudo |
| `keys list` | No | Built | Written, never compiled |
| `keys add <key>` | No | Built | Written, never compiled |
| `keys remove <key> \| --all` | No | Built | Written, never compiled |
| `keys lock`, `keys unlock` | No | Built | Written, never compiled |
| `keys generate [name]` | No | Built | Written, never compiled |
| `keys add-new [name]` | No | Built | Written, never compiled |
| `setup` | Asks once | Milestone 2 | Milestone 4 |
| `config` | No | Milestone 4 | Milestone 4 |
| `env [--shell]` | No | Milestone 4 | Milestone 4 |
| `sudo-env` | Yes, to install | Not needed | Milestone 4 |

"Built" means it passes `just confidence`. [Verification](#verification) says which built commands have run against a real agent.

### What each command does

**`status`** shows the native agent's state, startup type and endpoint. For example: "running (automatic) at `\\.\pipe\openssh-ssh-agent`". It will also list the other agents `detect` finds, and say which one `ssh` uses.

**`start`** starts the agent and prints its endpoint. A disabled agent can't be started; the error says to run `enable --elevate` first.

**`stop`** stops the agent. On Windows, its keys stay stored and come back on the next start.

**`enable`** lets the agent start when asked. On Windows it turns Disabled into Manual, and leaves Manual or Automatic alone. It doesn't start the agent.

**`disable`** stops the agent from starting at all. If it's running, it keeps running until stopped.

**`autostart on|off`** switches between Automatic and Manual. It refuses on a disabled agent and says to run `enable`.

**`--elevate`** reruns the one command it's given with admin rights, through UAC on Windows. The elevated copy writes to the same console, and its exit code is passed on. Without admin rights, an "access denied" error says to add `--elevate`.

**`keys list`** shows the `.pub` files in `~/.ssh` and the keys the agent holds, merged into one table.
- Each row reads "in agent" or "not in agent", with the fingerprint, comment, key type and file.
- A key the agent holds with no matching file is marked "(no matching key file)".
- With nothing in either, it prints "no keys in the SSH agent, and no public key files in {folder}".
- Some problems are reported after the list, on standard error, without stopping it: an unknown home folder, an unreadable `.pub`, or an agent that isn't running (with the command that starts it).

**`keys add <key>`**:
1. It checks that the agent is running before anything else.
2. It finds the private key. `<key>` can be:
   - the private key
   - its `.pub`
   - the fingerprint of a key in `~/.ssh`
3. If the agent already holds the key, it prints "the SSH agent already holds {key}" and stops, so nobody types a passphrase for nothing. That check needs the `.pub` beside the private key.
4. Otherwise it runs the system `ssh-add`, with `SSH_AUTH_SOCK` set to the endpoint it checked. `ssh-add` asks for the passphrase and prints what it added.

On Windows, the agent keeps the key across restarts until `keys remove` removes it.

**`keys remove <key>`** removes one key from the agent and prints "removed {key}".
- It checks that the agent is running, and that the agent holds the key.
- `<key>` can be the fingerprint, the private key or its `.pub`. A file is read only through its `.pub`.
- **`--all`** removes every key and prints "removed every key from the SSH agent". `--all` and a key can't be given together.
- Key files on disk are never touched. On Windows, removal lasts across restarts.

**`keys lock`** locks the agent: it keeps its keys, but lists none and signs nothing until it's unlocked.
- It checks that the agent is running.
- It asks for a passphrase ("Passphrase to lock the SSH agent:", then "Type it again:"), and refuses an empty passphrase or two that differ.
- It prints "locked the SSH agent; `sshepherd keys unlock` unlocks it".
- If the agent refuses, the error says it may be locked already, or may not support locking.

**`keys unlock`** unlocks the agent and prints "unlocked the SSH agent".
- It checks that the agent is running.
- It asks once ("Passphrase to unlock the SSH agent:").
- If the agent refuses, the error says the passphrase may be wrong, or the agent wasn't locked.

**`keys generate [name] [--type ed25519|rsa|ecdsa] [--comment text]`** makes a key pair with the system `ssh-keygen`, which asks for the passphrase. It doesn't add the key to the agent, and doesn't need the agent running.
- **Where the key goes:**
  - A plain name, such as `github`, goes in `~/.ssh`.
  - A path is used as given.
  - With no name, the key gets the usual name for its type, such as `id_ed25519`.
  - A name ending in `.pub` is refused.
- **Never writes over a file:** it refuses if either file of the pair already exists. It creates `~/.ssh` if that's missing, with mode 0700 off Windows.
- **The comment** defaults to `ssh-keygen`'s: the user and computer name.
- **Afterwards it prints:**
  - "created {fingerprint} {comment} ({type})"
  - "private key, keep it secret: {path}"
  - "public key, give it to servers and sites such as GitHub: {path}"

**`keys add-new [name] [--type …] [--comment text]`** takes the same arguments as `generate`. Both use one `NewKeyArguments`, so they can't drift apart.
1. It checks that the agent is running.
2. It makes the key as `generate` does.
3. It adds it as `keys add` does.

The passphrase is typed twice: once for `ssh-keygen`, then once for `ssh-add`. If adding fails, the key stays on disk, and the error gives the `sshepherd keys add <path>` command that adds it.

**`setup`** (planned) elevates once, so later commands need no admin.
- **Windows:** change the service's security descriptor, the way `sc sdset` does (`SetServiceObjectSecurity`), so the user can stop the agent too. Running `enable` once with autostart on is the other way to avoid repeated prompts.
- **Linux and macOS:** write the sudoers drop-in or system config described under privilege handling.

**`config`** (planned) writes the managed `IdentityAgent` block into `~/.ssh/config`.

**`env [--shell]`** (planned) prints the environment for `eval` in bash, zsh or fish, or for PowerShell.

**`sudo-env`** (planned) prints the `env_keep` snippet, or installs it as a sudoers drop-in.

## Privilege handling

There are two separate problems:
- running sshepherd's own admin-only commands
- letting programs run under sudo or as admin use the agent

### Running admin-only commands

The whole program never needs admin. Only the operations below need elevation, and only the commands that perform them ask for it.

| Operation | Needs elevation? |
|---|---|
| Enable or disable the Windows `ssh-agent` service, or switch autostart | Yes, each time |
| Start the Windows service once it's enabled | No. The default permissions let Authenticated Users start it (`sc sdshow ssh-agent`) |
| Stop the Windows service | Yes, until `setup` changes the service's permissions |
| Write `/etc/ssh/ssh_config.d/*` or a sudoers drop-in | Yes |
| Install system-wide systemd units or launchd LaunchDaemons | Yes, but rarely needed |
| Per-user systemd units, LaunchAgents, `~/.ssh/config`, managing keys | No |

**Under sudo on Linux and macOS**, `$HOME`, `~` and `XDG_RUNTIME_DIR` may point at root's folders. So sshepherd will:
- work out the real user from `SUDO_UID` and `SUDO_USER`
- `chown` any file it makes in the user's home back to them
- never leave a root-owned socket or config file in the user's home

**The `ssh-agent` service on Windows** runs as LocalSystem, and keeps a separate key store for each user SID. sshepherd never runs an agent of its own elevated.

Rules for every elevated operation:
- Show exactly what will change, and offer `--dry-run`.
- Make the operation idempotent.
- Leave passwords to UAC, sudo or polkit.
- Never ship a setuid binary.

### Using the agent from programs run with sudo or as admin

**Unix.** `sudo` resets the environment, so `SSH_AUTH_SOCK` disappears.
- **For one command:** `sudo --preserve-env=SSH_AUTH_SOCK git pull`.
- **Permanently:** a sudoers drop-in such as `/etc/sudoers.d/ssh-agent` containing `Defaults env_keep += "SSH_AUTH_SOCK"`. sshepherd validates it with `visudo -cf` before installing it, because a broken sudoers file can lock the user out of sudo.
- **Root reaching the socket** is expected, even though the socket is mode 0600. Anyone with root can use the agent anyway.
- **`sudo -u otheruser`** can't reach the socket, and sshepherd won't "fix" that. Loosening the socket's permissions would let another account use the keys.

**Windows.**
- **An elevated process** runs as the same user SID, so it should see the same keys. A test should confirm this.
- **`runas /user:Other`** runs as a different SID, with its own separate key store.
- **Git Bash's emulated socket** is found through an environment variable, which a new elevated window may not inherit. sshepherd should be able to rediscover it, or point Git Bash at the native pipe.

## Verification

Last checked against the code on 2026-11-27. Nothing is committed to git yet.

### Tests

`just confidence` passes with 93 unit tests: core 37, cli 40, platform 16. They cover:
- **The agent protocol, against a fake agent:**
  - the bytes sent for list, remove, remove-all, lock and unlock
  - success and refusal replies
  - unexpected, truncated and oversized replies
- **Key data:**
  - fingerprints, checked against `ssh-keygen -lf` for a throwaway test key
  - `.pub` parsing
  - `.pub` and private key paths
  - the `~/.ssh` scan
- **The CLI:**
  - parsing a key argument, and finding its private key
  - where a new key goes, and refusing existing files
  - the passphrase checks
  - `generate`/`add-new` argument parsing
  - `keys list` rows
  - the error conversions and messages
  - the elevation command line
- **The platform:**
  - how the Windows service's states and start types are read
  - the poll interval
  - the `ssh-keygen` and `ssh-add` command lines, including `SSH_AUTH_SOCK`

### Run against the real agent

These were run on the Windows development machine. Its agent was running, held no keys, and `~/.ssh` held no key files.

| Command | Run live |
|---|---|
| `status` | Yes: "running (automatic) at `\\.\pipe\openssh-ssh-agent`" |
| `start` | Yes |
| `stop`, `enable`, `disable`, `autostart`, `--elevate` | No. They need UAC, or would change the real service |
| `keys list` | Yes, with no keys anywhere |
| `keys remove` | Only cases that change nothing: a fingerprint the agent doesn't hold, a missing file, no argument |
| `keys lock`, `keys unlock` | No. The prompt needs a person at a console |
| `keys generate` | Only the refusals: a `.pub` name, and an existing file. `ssh-keygen` was reached, and waited for a passphrase |
| `keys add` | Only the refusals: a missing file, a `.pub` with no private key, a fingerprint with no key file, no argument |
| `keys add-new` | Only the help text and the existing-file refusal |
| Windows `ssh-add` and `SSH_AUTH_SOCK` | Yes, read-only with `ssh-add -l`: a missing pipe fails, and the real pipe works |

### Not yet verified

- **Real key operations:** no real key has been made, added, removed, locked or unlocked. Each needs a passphrase typed at a console, or changes the real agent.
- **Locking on Windows:** whether the Windows agent supports locking at all.
- **The admin commands:** `stop`, `enable`, `disable`, `autostart` and `--elevate` against the real service.
- **Linux and macOS:** none of the code has been compiled. The cross targets aren't installed, so `just check-cross` hasn't run.

## Milestones

| # | Milestone | Status |
|---|---|---|
| 1 | Workspace scaffold | Done |
| 2 | Windows agent | Built, except `setup` and `detect` |
| 3 | Linux and macOS | Not started |
| 4 | Config and shell integration | Not started |
| 5 | Key operations | Built on Windows; Linux and macOS come with milestone 3 |
| 6 | CI | Not started |
| 7 | Bridge mode (design B) | Not started |

1. **Workspace scaffold.** The three crates, the error layout, the licence and package metadata, the workspace lints, and the `Justfile`.
2. **Windows agent.** `status`, `start`, `stop`, `enable`, `disable`, `autostart` and `--elevate`, against the Windows service. Remaining work:
   - Build `setup`, so `stop` needs no admin.
   - Write `detect` for Windows, to find Pageant, Git for Windows' MSYS agent, 1Password and others, and have `status` list them. It returns nothing yet, so `status` reports only the native agent.
   - Run the admin commands against the real service at a console.
3. **Linux and macOS.**
   - The Linux backend: systemd user units, or a plain `ssh-agent` spawn.
   - The macOS backend: launchd.
   - `detect` for both, to find competing agents.
   - Every `keys` command compiled with `just check-cross`, tested, and run against each platform's real agent.
4. **Config and shell integration.** `config` (the managed `IdentityAgent` block), `env` for each shell, `sudo-env`, and `setup` and `--elevate` for Linux and macOS.
5. **Key operations.** `keys list`, `add`, `remove`, `lock`, `unlock`, `generate` and `add-new`, for every platform. Remaining work on Windows:
   - Run a real add, remove, lock, unlock and generate at a console.
   - Find out whether the Windows agent supports locking.

   Planned improvements:
   - **Show a locked agent.** While the agent is locked, `keys list` shows every key file as "not in agent". The protocol answers a locked agent the same as an empty one, so this needs a hint rather than a check.
   - **`keys add` with no key** should add the default keys, as plain `ssh-add` does.
   - **More `keys add` options:** a key lifetime (`ssh-add -t`) and confirm-on-use (`ssh-add -c`).
6. **CI.** GitHub Actions on Linux, macOS and Windows runners, plus prebuilt binaries.
7. **Bridge mode (design B).** Our own agent, or a relay, serving the named pipe, the MSYS socket and WSL.

Also planned, outside the milestones:

- **Plain paths in errors.** Path errors print paths in Rust's debug form, so Windows paths show doubled backslashes, like `"C:\\Users\\me\\.ssh"`. Print them as the user would type them.
- **Docs:**
  - `README_win.md` first. Among other things, it tells users running `ssh-add` themselves to use `C:\Windows\System32\OpenSSH\ssh-add.exe`, because Git Bash's own `ssh-add` can't see the Windows agent.
  - Then a README for each other platform.
  - Then a short `README.md` that summarises them and points to each.
- **Publishing:** give the path dependencies versions, then publish `sshepherd-core` and `sshepherd-platform` before `sshepherd`.

## Conventions and development

- **Code style:** the project's `rust-standards` skill (`.claude/skills/rust-standards/SKILL.md`):
  - one type per file
  - each `mod.rs` holds only docs, `mod` declarations and re-exports
  - modules grouped into folders by concern
  - `pub(crate)` by default
  - named constants with doc comments instead of bare literals
  - no `as` casts to paper over conversions
- **Workspace lints:** `unwrap_used`, `expect_used`, `panic` and `unused_must_use` are denied.
- **Tests** live in each crate's `src/tests/`, named `given_<setup>_when_<action>_then_<expectation>`, with `// given`, `// when` and `// then` sections.
- **The `Justfile`** has these recipes:
  - `confidence`, which runs fmt, check, clippy, test, doc, build and release in turn
  - `fmt`, `check`, `clippy` (with `-D warnings`), `test`, `doc` (with warnings denied)
  - `targets`, `check-cross`, `build`, `release`
- **The review hook** (`.claude/hooks/review_on_stop.py`) checks each change against `.claude/review/rules.md`.
- **A stale build cache** can make cargo report missing items that exist. Touching each crate's root file (`lib.rs`, `main.rs`) clears it.

## Effort

A minimum version is a modest project: status, start/stop, autostart, `IdentityAgent` config, and key list and add, on all three OSes. Most of the time goes on the long tail: the Windows agents, competing agents, and shell integration for bash, zsh, fish and PowerShell.

## Prior art

- funtoo's `keychain` script (Unix)
- `wsl-ssh-agent` and `npiperelay` (Windows/WSL bridging)
