# sshepherd on Linux: implementation plan

This plan covers every sshepherd feature on Linux. For each one it gives how Linux handles that thing, how sshepherd will implement it, what exists today, and the steps to build and verify it. The goals, shared design and order across platforms are in [PLAN.md](PLAN.md).

Nothing in this plan has run on Linux yet. The shared code (agent protocol client, key data, key commands) has a Unix path that has never been compiled, because the Linux target isn't installed on the development machine. Facts marked **(to verify)** come from general knowledge and must be checked on a real Linux system.

## How Linux handles the agent

| | |
|---|---|
| **Agent** | No single one. Common setups: OpenSSH's `ssh-agent`, started by the desktop session, a shell profile (`eval $(ssh-agent)`) or a systemd user unit; gnome-keyring or gcr's agent on GNOME; gpg-agent with `enable-ssh-support`; 1Password; Bitwarden |
| **Transport** | A Unix domain socket |
| **How clients find it** | `SSH_AUTH_SOCK` in the environment, or `IdentityAgent` in `~/.ssh/config`, which takes precedence over the environment |
| **Start/stop** | Spawn `ssh-agent`, or `systemctl --user` for a unit. Neither needs root |
| **Key lifetime** | Lost when the agent stops |
| **OpenSSH programs** | `ssh-keygen` and `ssh-add` on the `PATH`, from the distribution's OpenSSH client package: `openssh-client` on Debian and Ubuntu, `openssh-clients` on Fedora, `openssh` on Arch **(to verify)** |
| **Key file permissions** | `~/.ssh` mode 0700, private keys 0600. `ssh` refuses a private key that others can read. `ssh-keygen` sets the key's mode |
| **Under sudo** | `sudo` resets the environment, so `SSH_AUTH_SOCK` disappears. `$HOME`, `~` and `XDG_RUNTIME_DIR` may point at root's folders |

## The agent sshepherd manages on Linux

**Proposed decision, not approved:** sshepherd manages its own OpenSSH `ssh-agent`, at a socket it owns. It reports any other agent it finds rather than taking it over. Commands that act on "the agent" act on sshepherd's agent.

**Why:** that gives the same behaviour as the native agent on Windows and macOS. sshepherd never fights gnome-keyring, gpg-agent or 1Password for their sockets.

**Endpoint (proposed):** `$XDG_RUNTIME_DIR/sshepherd/agent.sock`. `XDG_RUNTIME_DIR` is per-user, mode 0700, and cleared at logout. If `XDG_RUNTIME_DIR` isn't set, fall back to a 0700 folder under `/tmp` named after the user ID.

**Two modes** **(proposed)**, chosen when sshepherd runs:
- **systemd mode,** when `systemctl --user` reaches a user manager. The agent runs as the user unit `sshepherd-agent.service`, with this command line:

  ```
  ExecStart=/usr/bin/ssh-agent -D -a %t/sshepherd/agent.sock
  ```

  The unit file goes in `~/.local/share/systemd/user/`, which is on the user unit search path. That leaves `~/.config/systemd/user/` free for systemd's own masks and links **(to verify that masking works with the unit there)**.
- **Process mode,** when there's no systemd user manager: containers, WSL without systemd, minimal systems. The agent is a spawned `ssh-agent -a <socket>`. Its PID is recorded in `$XDG_RUNTIME_DIR/sshepherd/agent.pid`.

**Open question:** whether to reuse a distribution-supplied `ssh-agent.service` user unit when one exists, instead of installing our own **(to verify which distributions ship one)**.

## Awaiting your approval

Each proposal below is marked **(proposed)** where it's defined, and stays a proposal until you approve it. Proposals for every OS are in [PLAN.md](PLAN.md#awaiting-your-approval).

| # | Proposal | Where |
|---|---|---|
| 1 | sshepherd runs its own `ssh-agent` at `$XDG_RUNTIME_DIR/sshepherd/agent.sock`, as a systemd user unit or a spawned process, with `enable` and `disable` as unmask and mask | [The agent sshepherd manages on Linux](#the-agent-sshepherd-manages-on-linux) |
| 2 | `env --start`, which starts the agent first. Only process mode needs it, because nothing else starts the agent at login | [`env`](PLAN.md#feature-env) |
| 3 | What `README_linux.md` covers | [Platform README](#feature-platform-readme-readme_linuxmd) |

## Progress overview

| Feature | Built | Verified | Next step |
|---|---|---|---|
| [First step: compile on Linux](#first-step-compile-on-linux) | No | No | Install the target; run `just check-cross`, then `just confidence` on Linux |
| [`status`](#feature-status) | Stub | No | Build in process mode, then systemd mode |
| [`start`](#feature-start) | Stub | No | Build in process mode, then systemd mode |
| [`stop`](#feature-stop) | Stub | No | Build in both modes |
| [`enable`, `disable`](#feature-enable-disable) | Stub | No | Build in systemd mode |
| [`autostart`](#feature-autostart) | Stub | No | Build in systemd mode |
| [`--elevate`](#feature---elevate) | Returns `ElevationUnsupported` | No | Build with sudo, falling back to pkexec |
| [`setup`](#feature-setup) | No | No | Build: the sudoers drop-in, then `enable` and `autostart on` |
| [Other-agent detection](#feature-other-agent-detection) | Stub returns nothing | No | Build: gcr, gnome-keyring, gpg-agent, 1Password, Bitwarden |
| [`keys list`](#feature-keys-list) | Shared code, never compiled | No | Compile, then run live against sshepherd's agent |
| [`keys add`](#feature-keys-add) | Shared code, never compiled | No | Compile, then run live; name the right package when `ssh-add` is missing |
| [`keys remove`](#feature-keys-remove) | Shared code, never compiled | No | Compile, then run live |
| [`keys lock`, `keys unlock`](#feature-keys-lock-keys-unlock) | Shared code, never compiled | No | Compile, then run live at a terminal |
| [`keys generate`](#feature-keys-generate) | Shared code, never compiled | No | Compile, then make a real key and check modes 700 and 600 |
| [`keys add-new`](#feature-keys-add-new) | Shared code, never compiled | No | Compile, then run live |
| [`config`](#feature-config) | No | No | Build the managed `IdentityAgent` block |
| [`env`](#feature-env) | No | No | Build for bash, zsh, fish and PowerShell |
| [`sudo-env`](#feature-sudo-env) | No | No | Build, with `visudo -cf` before installing |
| [Bridge mode](#feature-bridge-mode) | Not needed |  |  |
| [Continuous integration](#feature-continuous-integration) | No | No | Add an `ubuntu-latest` job with live key checks |
| [Platform README (`README_linux.md`)](#feature-platform-readme-readme_linuxmd) | No | No | Write it |

> ## Features
>
> Each feature is built to its definition in [PLAN.md](PLAN.md#feature-definitions), including the rules for every feature: say what happened, including when nothing needed changing; name the fix in every error; fail at once when a prompt has no terminal; and exit with 0 or 1 as the definition says. The shared code's gaps from the definitions are listed in [PLAN_win.md](PLAN_win.md), and closing them there closes them on Linux too.
>
>> ### First step: compile on Linux
>>
>>> #### Steps:
>>> 1. Install the Linux target on the development machine (`rustup target add x86_64-unknown-linux-gnu`), and run `just check-cross`. Fix everything it reports in the `cfg(unix)` and `cfg(not(windows))` paths:
>>>    - `AgentStream` as a `UnixStream`
>>>    - `open_unix_socket`
>>>    - `SystemProgram` finding programs on the `PATH`
>>>    - `NewKeyPath` creating `.ssh` with mode 0700
>>>    - `Error::not_implemented`
>>>    - `ElevationUnsupported`
>>> 2. Run `just confidence` on a real Linux machine, or in WSL with a Linux toolchain, so the unit tests run there too.
>>
>>> #### Verify:
>>> `just confidence` passes on Linux.
>
>> ### Feature: `status`
>>
>>> #### On Linux:
>>> an agent is running if its socket accepts a connection. A systemd unit also has a state and an enablement state.
>>
>>> #### Implementation:
>>> - **systemd mode:** run `systemctl --user show sshepherd-agent.service -p LoadState,ActiveState,UnitFileState`.
>>>   - `LoadState=not-found` means `NotInstalled`.
>>>   - `ActiveState` maps `active` to `Running(UnixSocket(path))`, `activating` to `Starting`, `deactivating` to `Stopping`, and `inactive` or `failed` to `Stopped`.
>>>   - `UnitFileState` maps `masked` to Disabled, `enabled` to Automatic, and anything else to Manual.
>>> - **Process mode:**
>>>   - A PID file whose process is alive, with a socket that accepts a connection, means Running.
>>>   - A PID file with no live process means Stopped, and the stale files are cleaned up.
>>>   - No PID file means Stopped. The startup type is Manual: process mode has no autostart.
>>> - **Both modes:** list the agents `detect` finds. Warn when `SSH_AUTH_SOCK` or an `IdentityAgent` line points somewhere other than sshepherd's agent, because `ssh` will use that one.
>>
>>> #### Verify:
>>> - Unit tests for parsing `systemctl show` output, and for the process-mode checks against a temporary folder.
>>> - Live on a systemd distribution and in a container without systemd.
>
>> ### Feature: `start`
>>
>>> #### Implementation:
>>> - **systemd mode:** run `systemctl --user start sshepherd-agent.service`, then wait until the socket accepts a connection, with the same stall rules as Windows. A masked unit gives `ServiceDisabled`, so the CLI says to run `enable`. A missing unit is installed first, as `enable` does.
>>> - **Process mode:** create the socket folder (0700), and run `ssh-agent -a <socket>`. It daemonizes. Record its PID from `SSH_AGENT_PID` in its output, then wait for the socket.
>>> - **Both modes:** print the endpoint. The agent is useless to `ssh` until `ssh` can find it, so print the next step too: `sshepherd config`, or `eval "$(sshepherd env)"`.
>>
>>> #### Verify:
>>> - Unit tests for parsing `ssh-agent`'s output.
>>> - Live in both modes. Then check `ssh-add -l` with `SSH_AUTH_SOCK` set to the endpoint says "The agent has no identities."
>
>> ### Feature: `stop`
>>
>>> #### On Linux:
>>> stopping the agent discards its keys.
>>
>>> #### Implementation:
>>> - **systemd mode:** run `systemctl --user stop sshepherd-agent.service`.
>>> - **Process mode:** signal the recorded PID with SIGTERM, then remove the PID file and the socket.
>>> - **Both modes:** already stopped counts as success. The message says the keys were discarded, the opposite of Windows.
>>
>>> #### Verify:
>>> live in both modes. Add a throwaway key, stop, start, and confirm it's gone.
>
>> ### Feature: `enable`, `disable`
>>
>>> #### On Linux, in systemd mode:
>>> - **`enable`:** write the unit file if it's missing, unmask the unit if it's masked, and run `systemctl --user daemon-reload`. That turns Disabled into Manual, and leaves Manual or Automatic alone. It doesn't start the agent.
>>> - **`disable`:** run `systemctl --user mask sshepherd-agent.service`, so it can't start. A running agent keeps running until stopped.
>>
>>> #### In process mode:
>>> there's nothing to enable. `enable` succeeds and says so. `disable` refuses, and explains that process mode only starts the agent when asked.
>>>
>>> Neither needs root.
>>
>>> #### Verify:
>>> - Unit tests for the unit file's contents.
>>> - Live: `enable`, `disable`, then `start`, which should refuse. Then `enable` and `start`, which should work.
>
>> ### Feature: `autostart`
>>
>>> #### On Linux, in systemd mode:
>>> - **`on`:** `systemctl --user enable sshepherd-agent.service`, with `WantedBy=default.target` in the unit, so it starts at login.
>>> - **`off`:** `systemctl --user disable sshepherd-agent.service`.
>>> - A masked unit refuses with `ServiceDisabled`, as on Windows.
>>
>>> #### In process mode:
>>> refuse. The error says there's no systemd user session, and that `eval "$(sshepherd env --start)"` in the shell profile starts the agent at login instead.
>>
>>> #### Verify:
>>> live. Turn autostart on, log out and in (or reboot a VM), and run `status`.
>
>> ### Feature: `--elevate`
>>
>>> #### On Linux:
>>> no agent or key command needs root. Root is needed only for system files: the sudoers drop-in and `/etc/ssh/ssh_config.d/`.
>>
>>> #### Implementation:
>>> 1. If `rustix::process::geteuid()` isn't root, rerun the same command as `sudo -- <sshepherd> <args>`. Use `pkexec` instead when there's no terminal but there is a desktop session.
>>> 2. Under sudo, work out the real user from `SUDO_UID` and `SUDO_USER`.
>>> 3. `chown` any file made in the user's home back to them.
>>> 4. Never leave a root-owned socket or config file in the user's home.
>>> 5. Never ask for or handle the password: sudo or polkit does that.
>>
>>> #### Verify:
>>> - Unit tests for building the sudo command line, and for reading `SUDO_UID`.
>>> - Live: `sudo-env --install --elevate` from a normal account.
>
>> ### Feature: `setup`
>>
>>> #### On Linux:
>>> there's no service permission to change. `setup` does the one-time system work that needs root:
>>> - install the sudoers drop-in from `sudo-env`, after confirmation
>>> - optionally, install a system-wide `/etc/ssh/ssh_config.d/` snippet with `IdentityAgent`, for all users' `ssh` **(to decide whether that's wanted)**
>>>
>>> Then it does the per-user steps without root: `enable` and `autostart on`.
>>>
>>> Every step shows exactly what will change first, offers `--dry-run`, and is idempotent.
>>
>>> #### Verify:
>>> live, with `--dry-run` first, then for real. Running it twice changes nothing the second time.
>
>> ### Feature: Other-agent detection
>>
>>> #### On Linux:
>>> several agents may claim `SSH_AUTH_SOCK`.
>>
>>> #### Implementation:
>>> look for each one, and report it as a `DetectedAgent`.
>>>
>>> | Agent | How to find it **(paths to verify)** |
>>> |---|---|
>>> | sshepherd's own | `$XDG_RUNTIME_DIR/sshepherd/agent.sock` |
>>> | gcr (GNOME 46+) | `$XDG_RUNTIME_DIR/gcr/ssh` |
>>> | gnome-keyring (older GNOME) | `$XDG_RUNTIME_DIR/keyring/ssh` |
>>> | gpg-agent | `gpgconf --list-dirs agent-ssh-socket` |
>>> | 1Password | `~/.1password/agent.sock` |
>>> | Bitwarden | `~/.bitwarden-ssh-agent.sock` |
>>> | A plain `ssh-agent` | `SSH_AUTH_SOCK` matching `/tmp/ssh-*/agent.*` |
>>>
>>> Also read which socket `ssh` itself will use: `IdentityAgent` from `ssh -G <any host>`, otherwise `SSH_AUTH_SOCK`. Mark that agent as the one in use. Every agent found is checked by connecting to it.
>>
>>> #### Verify:
>>> - Unit tests for matching each path to an `AgentKind`.
>>> - Live on GNOME, and with gpg-agent's SSH support turned on.
>
>> ### Feature: `keys list`
>>
>>> #### On Linux:
>>> the same as every platform: the `.pub` files in `~/.ssh`, merged with the keys the agent holds.
>>
>>> #### Implementation:
>>> the shared code (`KeyFileScan`, `AgentClient::list_keys`, `key_rows`) over a `UnixStream` to sshepherd's socket. Nothing Linux-specific beyond the endpoint.
>>
>>> #### Verify:
>>> - The shared unit tests, run on Linux.
>>> - Live with a running agent: add a key with `ssh-add`, then check `keys list` shows it "in agent".
>>
>>> #### Also required by the definition:
>>> a hint when the agent may be locked. A locked OpenSSH agent lists no keys, so every file shows "not in agent".
>
>> ### Feature: `keys add`
>>
>>> #### On Linux:
>>> `ssh-add` finds the agent through `SSH_AUTH_SOCK`.
>>
>>> #### Implementation:
>>> the shared code. `SshAdd` runs `ssh-add <private key>` from the `PATH`, with `SSH_AUTH_SOCK` set to sshepherd's socket, so the key goes to sshepherd's agent even when the environment names gnome-keyring or another agent. A missing `ssh-add` gives `ProgramMissing`. Make its hint name the right package for the distribution **(to decide how to find the distribution: `/etc/os-release`)**.
>>
>>> #### Verify:
>>> - The shared unit tests on Linux.
>>> - Live: add a throwaway key with a passphrase, then check `keys list`.
>>
>>> #### Also required by the definition:
>>> - With no key, add the standard key files in `~/.ssh` that exist, and refuse when there are none, naming `sshepherd keys generate`.
>>> - Check for a terminal before running `ssh-add`, and fail at once without one.
>
>> ### Feature: `keys remove`
>>
>>> #### On Linux:
>>> the same protocol messages (18 and 19). Removal lasts only until the agent stops, since stopping discards every key anyway.
>>
>>> #### Implementation:
>>> the shared code over the socket.
>>
>>> #### Verify:
>>> - The shared unit tests on Linux.
>>> - Live: remove by file, remove by fingerprint, and `--all`.
>
>> ### Feature: `keys lock`, `keys unlock`
>>
>>> #### On Linux:
>>> OpenSSH's `ssh-agent` supports locking. While locked, it lists no keys and signs nothing.
>>
>>> #### Implementation:
>>> the shared code. `rpassword` reads from `/dev/tty`. The passphrase is wiped with `zeroize`. With no terminal, both fail at once.
>>
>>> #### Verify:
>>> - The shared unit tests on Linux.
>>> - Live at a terminal: lock, list (no keys), unlock with a wrong passphrase, then unlock with the right one.
>
>> ### Feature: `keys generate`
>>
>>> #### On Linux:
>>> `ssh-keygen` from the `PATH` writes the private key with mode 0600.
>>
>>> #### Implementation:
>>> the shared code. `SshKeygen` runs `ssh-keygen -t <type> -f <path> [-C <comment>]` from the `PATH`. `NewKeyPath::create_folder` makes a missing `~/.ssh` with mode 0700, through `DirBuilderExt::mode`. Under sudo, the real user's home is used and the files are `chown`ed back. That comes with `--elevate`.
>>
>>> #### Verify:
>>> - The shared unit tests on Linux, including a test that a new `.ssh` folder gets mode 0700.
>>> - Live: make a key, check `stat -c %a` gives 700 for the folder and 600 for the private key, then `ssh -i <key>` accepts it.
>
>> ### Feature: `keys add-new`
>>
>>> #### Implementation:
>>> the shared code. Check that sshepherd's agent is running, make the key, then add it. The passphrase is typed twice.
>>
>>> #### Verify:
>>> live: make and add a throwaway key, then check `keys list`.
>
>> ### Feature: `config`
>>
>>> #### On Linux:
>>> this is the main way to make every `ssh` use sshepherd's agent whatever the shell, because `IdentityAgent` overrides `SSH_AUTH_SOCK`.
>>
>>> #### Implementation:
>>> 1. Write a managed block between marker comments at the top of `~/.ssh/config`, so it applies before any `Host` block:
>>>
>>>    ```
>>>    # >>> sshepherd >>>
>>>    Host *
>>>        IdentityAgent ${XDG_RUNTIME_DIR}/sshepherd/agent.sock
>>>    # <<< sshepherd <<<
>>>    ```
>>>
>>>    Whether every supported OpenSSH version expands `${XDG_RUNTIME_DIR}` there is **(to verify)**; if not, write the expanded path.
>>> 2. Leave the rest of the file alone.
>>> 3. Create the file with mode 0600 if it's missing, and keep its mode otherwise. `ssh` refuses a config that others can write.
>>> 4. Show the change first, and offer `--dry-run`.
>>
>>> #### Verify:
>>> - Unit tests for inserting and replacing the block.
>>> - Live: after `config`, `ssh -G example.com | grep identityagent` shows the socket.
>
>> ### Feature: `env`
>>
>>> #### On Linux:
>>> for shells and programs that read `SSH_AUTH_SOCK` rather than `~/.ssh/config`.
>>
>>> #### Implementation:
>>> print code to `eval`:
>>> - **bash and zsh:** `export SSH_AUTH_SOCK=<socket>; unset SSH_AGENT_PID`
>>> - **fish:** `set -gx SSH_AUTH_SOCK <socket>; set -e SSH_AGENT_PID`
>>> - **PowerShell:** `$env:SSH_AUTH_SOCK = '<socket>'`
>>>
>>> The shell comes from `--shell`, otherwise from `$SHELL`. `--start` starts the agent first, for process mode.
>>
>>> #### Verify:
>>> - Unit tests for each shell's output, including socket paths with spaces.
>>> - Live in bash, zsh and fish: `eval "$(sshepherd env)"`, then `ssh-add -l`.
>
>> ### Feature: `sudo-env`
>>
>>> #### On Linux:
>>> `sudo` drops `SSH_AUTH_SOCK`, so `sudo git pull` can't use the agent.
>>
>>> #### Implementation:
>>> 1. **By default,** print the one-off form, `sudo --preserve-env=SSH_AUTH_SOCK …`, and the drop-in line, `Defaults env_keep += "SSH_AUTH_SOCK"`.
>>> 2. **With `--install --elevate`:**
>>>    - Write the drop-in to a temporary file.
>>>    - Validate it with `visudo -cf`, because a broken sudoers file can lock the user out of sudo.
>>>    - Install it as `/etc/sudoers.d/ssh-agent`, mode 0440.
>>> 3. Root reaching the user's socket is expected: anyone with root can use the agent anyway.
>>> 4. `sudo -u otheruser` can't reach the socket, and sshepherd won't loosen the socket's permissions to "fix" that.
>>
>>> #### Verify:
>>> - Unit tests for the drop-in text.
>>> - Live on a VM: `sudo-env --install --elevate`, then `sudo ssh-add -l` lists the user's keys.
>
>> ### Feature: Bridge mode
>>
>>> #### On Linux:
>>> not needed. Every Linux SSH client uses a Unix socket. WSL bridging belongs to the [Windows plan](PLAN_win.md#feature-bridge-mode).
>
>> ### Feature: Continuous integration
>>
>>> #### Implementation:
>>> a GitHub Actions `ubuntu-latest` job that runs `just confidence`. Hosted runners have OpenSSH, so the job can also verify the key commands against a real agent on every change:
>>> 1. Start the agent in process mode, since a runner has no systemd user session **(to verify)**.
>>> 2. Run `keys generate`, `keys add`, `keys list`, `keys lock`, `keys unlock` and `keys remove`, with a passphrase-free key.
>>>
>>> Build a release binary as an artifact.
>
>> ### Feature: Platform README (`README_linux.md`)
>>
>>> #### Not written:
>>> It will cover, **(proposed)**:
>>> - installing OpenSSH
>>> - `start`, `autostart on` and `config`
>>> - the two modes
>>> - living with gnome-keyring, gpg-agent or 1Password
>>> - `env` for each shell
>>> - `sudo-env`

## Order of work on Linux

1. Compile on Linux, and get `just confidence` passing there.
2. `status`, `start` and `stop` in process mode, which works everywhere, then in systemd mode.
3. Run the key commands live against sshepherd's agent.
4. `enable`, `disable` and `autostart` in systemd mode.
5. `config` and `env`, so `ssh` finds the agent.
6. Other-agent detection, and the conflict warnings in `status`.
7. CI on `ubuntu-latest`, with the live key checks.
8. `--elevate`, `sudo-env` and `setup`.
9. `README_linux.md`.
