# sshepherd on macOS: implementation plan

This plan covers every sshepherd feature on macOS. For each one it gives how macOS handles that thing, how sshepherd will implement it, what exists today, and the steps to build and verify it. The goals, shared design and order across platforms are in [PLAN.md](PLAN.md).

Nothing in this plan has run on macOS yet. The shared code has a Unix path that has never been compiled for macOS. Facts marked **(to verify)** come from general knowledge and must be checked on a real Mac.

## How macOS handles the agent

| | |
|---|---|
| **Agent** | Apple's OpenSSH `ssh-agent`, run per user by launchd as the LaunchAgent `com.openssh.ssh-agent`, from `/System/Library/LaunchAgents/com.openssh.ssh-agent.plist` **(to verify the label and path)** |
| **How it starts** | launchd creates the socket at login and starts the agent on the first connection. It's always available, and needs no start command |
| **Transport** | A Unix domain socket, at a path like `/private/tmp/com.apple.launchd.XXXXXXXX/Listeners` |
| **How clients find it** | `SSH_AUTH_SOCK`, which launchd sets for the user's session. `IdentityAgent` in `~/.ssh/config` takes precedence |
| **Key lifetime** | Lost when the agent stops. Apple's `ssh-add --apple-use-keychain` stores the passphrase in the login Keychain, and `ssh-add --apple-load-keychain` adds those keys again |
| **OpenSSH programs** | Apple's `/usr/bin/ssh-keygen` and `/usr/bin/ssh-add`. Homebrew's OpenSSH may come first on the `PATH`, and its `ssh-add` lacks the `--apple-*` options |
| **Key file permissions** | `~/.ssh` mode 0700, private keys 0600, as on Linux |
| **System protection** | The LaunchAgent plist is SIP-protected and can't be edited. `launchctl enable` and `disable` keep a per-user override instead **(to verify)** |
| **Under sudo** | `sudo` resets the environment, so `SSH_AUTH_SOCK` disappears, as on Linux |

## The agent sshepherd manages on macOS

**Decision, from Design A (manage each platform's own agent):** sshepherd manages Apple's launchd agent, `com.openssh.ssh-agent` in the user's GUI domain (`gui/<uid>`), and never runs an agent of its own. Its endpoint is the socket launchd advertises: `launchctl getenv SSH_AUTH_SOCK`, falling back to `SSH_AUTH_SOCK` in the environment.

**Proposed decision, not approved:** on macOS, sshepherd runs `/usr/bin/ssh-keygen` and `/usr/bin/ssh-add` by full path, as it runs the System32 copies on Windows.

**Why:** Apple's copies support Keychain, and Homebrew's copies don't. This means changing `SystemProgram` (`crates/platform/src/openssh/system_program.rs`), which today uses the `PATH` on every non-Windows platform.

## Awaiting your approval

Each proposal below is marked **(proposed)** where it's defined, and stays a proposal until you approve it. Proposals for every OS are in [PLAN.md](PLAN.md#awaiting-your-approval).

| # | Proposal | Where |
|---|---|---|
| 1 | sshepherd runs `/usr/bin/ssh-keygen` and `/usr/bin/ssh-add` by full path | [The agent sshepherd manages on macOS](#the-agent-sshepherd-manages-on-macos) |
| 2 | Other-agent detection adds Secretive as a new agent kind | [Other-agent detection](#feature-other-agent-detection) |
| 3 | The Keychain option names: `--keychain`, `--keychain-load` and `config --keychain`. Keychain support exists only on macOS | [Keychain support](PLAN.md#feature-keychain-support) |
| 4 | What `README_macos.md` covers | [Platform README](#feature-platform-readme-readme_macosmd) |

## Progress overview

| Feature | Built | Verified | Next step |
|---|---|---|---|
| [First step: compile on macOS](#first-step-compile-on-macos) | No | No | Install the targets; run `just check-cross`; use `/usr/bin` tools |
| [`status`](#feature-status) | Stub | No | Build from `launchctl print` and `getenv` |
| [`start`](#feature-start) | Stub | No | Build with `launchctl kickstart` |
| [`stop`](#feature-stop) | Stub | No | Build with `launchctl kill` |
| [`enable`, `disable`](#feature-enable-disable) | Stub | No | Build with `launchctl enable` and `disable` |
| [`autostart`](#feature-autostart) | Stub | No | Build the on-demand explanation |
| [`--elevate`](#feature---elevate) | Returns `ElevationUnsupported` | No | Build with sudo |
| [`setup`](#feature-setup) | No | No | Build: the sudoers drop-in, `enable`, `config` |
| [Other-agent detection](#feature-other-agent-detection) | Stub returns nothing | No | Build: 1Password, Secretive, gpg-agent, Bitwarden |
| [`keys list`](#feature-keys-list) | Shared code, never compiled | No | Compile, then run live against the launchd agent |
| [`keys add`](#feature-keys-add) | Shared code, never compiled | No | Compile, then run live; add `--keychain` |
| [`keys remove`](#feature-keys-remove) | Shared code, never compiled | No | Compile, then run live |
| [`keys lock`, `keys unlock`](#feature-keys-lock-keys-unlock) | Shared code, never compiled | No | Compile, then run live at a terminal |
| [`keys generate`](#feature-keys-generate) | Shared code, never compiled | No | Compile, then make a real key and check modes 700 and 600 |
| [`keys add-new`](#feature-keys-add-new) | Shared code, never compiled | No | Compile, then run live, with and without `--keychain` |
| [Keychain support](#feature-keychain-support) | No | No | Build `--keychain` and `--keychain-load` |
| [`config`](#feature-config) | No | No | Build the managed block, with `--keychain` |
| [`env`](#feature-env) | No | No | Build, with zsh as the default |
| [`sudo-env`](#feature-sudo-env) | No | No | Build, with `visudo -cf` before installing |
| [Bridge mode](#feature-bridge-mode) | Not needed |  |  |
| [Continuous integration](#feature-continuous-integration) | No | No | Add a `macos-latest` job |
| [Platform README (`README_macos.md`)](#feature-platform-readme-readme_macosmd) | No | No | Write it |

> ## Features
>
> Each feature is built to its definition in [PLAN.md](PLAN.md#feature-definitions), including the rules for every feature: say what happened, including when nothing needed changing; name the fix in every error; fail at once when a prompt has no terminal; and exit with 0 or 1 as the definition says. The shared code's gaps from the definitions are listed in [PLAN_win.md](PLAN_win.md), and closing them there closes them on macOS too.
>
>> ### First step: compile on macOS
>>
>>> #### Steps:
>>> 1. Install the macOS targets (`rustup target add aarch64-apple-darwin x86_64-apple-darwin`), and run `just check-cross` to check the `cfg(target_os = "macos")` and `cfg(unix)` paths.
>>> 2. Make `SystemProgram` use `/usr/bin/<name>` on macOS.
>>> 3. Run `just confidence` on a real Mac, or a macOS CI runner, so the unit tests run there too.
>>
>>> #### Verify:
>>> `just confidence` passes on macOS.
>
>> ### Feature: `status`
>>
>>> #### On macOS:
>>> launchd knows whether the agent's job is loaded, running or disabled.
>>
>>> #### Implementation:
>>> 1. Run `launchctl print gui/<uid>/com.openssh.ssh-agent`.
>>>    - A job that isn't found means `NotInstalled`.
>>>    - `state = running` means `Running(UnixSocket(path))`.
>>>    - Otherwise it's `Stopped`. The agent starts on the next connection, and the CLI says so.
>>> 2. Run `launchctl print-disabled gui/<uid>`. If it lists the job as disabled, the startup type is Disabled. Otherwise it's Automatic, because launchd starts the agent on demand from login onward.
>>> 3. List the agents `detect` finds. Warn when `SSH_AUTH_SOCK` or an `IdentityAgent` line points somewhere else.
>>>
>>> **(To verify:** the exact `launchctl print` and `print-disabled` output on current macOS versions.)
>>
>>> #### Verify:
>>> - Unit tests that parse saved `launchctl` output.
>>> - Live on a Mac.
>
>> ### Feature: `start`
>>
>>> #### On macOS:
>>> the agent starts by itself on the first connection.
>>
>>> #### Implementation:
>>> 1. Run `launchctl kickstart gui/<uid>/com.openssh.ssh-agent`, or simply connect to the socket. Then wait until the socket accepts a connection.
>>> 2. A disabled job gives `ServiceDisabled`, so the CLI says to run `enable`.
>>> 3. Print the endpoint.
>>
>>> #### Verify:
>>> live. Stop, start, then `ssh-add -l`.
>
>> ### Feature: `stop`
>>
>>> #### On macOS:
>>> stopping discards the agent's keys, unless they're stored in Keychain. launchd starts the agent again on the next connection.
>>
>>> #### Implementation:
>>> 1. Run `launchctl kill SIGTERM gui/<uid>/com.openssh.ssh-agent`.
>>> 2. Already stopped counts as success.
>>> 3. The message says the keys were discarded, that Keychain keys come back with `keys add --keychain-load`, and that the agent restarts on the next connection.
>>>
>>> No admin is needed.
>>
>>> #### Verify:
>>> live. Add a key, stop, then confirm `keys list` no longer shows it in the agent.
>
>> ### Feature: `enable`, `disable`
>>
>>> #### On macOS:
>>> the per-user override set by `launchctl enable` and `disable`.
>>
>>> #### Implementation:
>>> - **`disable`:** run `launchctl disable gui/<uid>/com.openssh.ssh-agent`, then `launchctl bootout gui/<uid>/com.openssh.ssh-agent`, so it stops now and doesn't come back.
>>> - **`enable`:** run `launchctl enable gui/<uid>/com.openssh.ssh-agent`, then `launchctl bootstrap gui/<uid> /System/Library/LaunchAgents/com.openssh.ssh-agent.plist`, so the socket is back without logging out.
>>> - After `bootstrap`, `SSH_AUTH_SOCK` may change. `status` reads it fresh from `launchctl getenv`.
>>>
>>> No admin is needed. **(To verify that each step works with SIP on.)**
>>
>>> #### Verify:
>>> live. `disable`, then `status` (disabled) and `ssh-add -l`, which should fail. Then `enable`, `status` and `ssh-add -l`, which should work.
>
>> ### Feature: `autostart`
>>
>>> #### On macOS:
>>> the agent is always on demand. There's no separate "start at login" setting to change.
>>
>>> #### Implementation:
>>> - `autostart on` succeeds, and says the agent already starts when first used.
>>> - `autostart off` refuses, and says that `disable` stops it from starting at all.
>>> - Both refuse on a disabled job, saying to run `enable`.
>>
>>> #### Verify:
>>> unit tests for the messages.
>
>> ### Feature: `--elevate`
>>
>>> #### On macOS:
>>> no agent or key command needs root. Root is needed only for the sudoers drop-in and `/etc/ssh/ssh_config.d/`.
>>
>>> #### Implementation:
>>> the same as Linux:
>>> - If `geteuid()` isn't root, rerun as `sudo -- <sshepherd> <args>`.
>>> - Work out the real user from `SUDO_UID` and `SUDO_USER`.
>>> - `chown` files made in the user's home back to them.
>>> - Never handle the password.
>>>
>>> Apple's helper-tool APIs (`SMAppService`) are only worth it for a GUI app, so they aren't used.
>>
>>> #### Verify:
>>> live: `sudo-env --install --elevate` from a normal account.
>
>> ### Feature: `setup`
>>
>>> #### On macOS:
>>> there's no permission to change on the agent itself. `setup` does the one-time work:
>>> - install the sudoers drop-in, with root and after confirmation
>>> - run `enable`
>>> - run `config`, with Keychain options if the user wants them
>>> - optionally, install a system-wide `/etc/ssh/ssh_config.d/` snippet, as on Linux **(to decide whether that's wanted)**
>>>
>>> Every step shows the change first, offers `--dry-run`, and is idempotent.
>>
>>> #### Verify:
>>> live, twice. The second run changes nothing.
>
>> ### Feature: Other-agent detection
>>
>>> #### On macOS:
>>> password managers and Secure Enclave tools run their own agents.
>>
>>> #### Implementation:
>>> look for each one, and report it as a `DetectedAgent`.
>>>
>>> | Agent | How to find it **(paths to verify)** |
>>> |---|---|
>>> | Apple's launchd agent | `launchctl getenv SSH_AUTH_SOCK` |
>>> | 1Password | `~/Library/Group Containers/2BUA8C4S2C.com.1password/t/agent.sock` |
>>> | Secretive | `~/Library/Containers/com.maxgoedjen.Secretive.SecretAgent/Data/socket.ssh` |
>>> | gpg-agent | `gpgconf --list-dirs agent-ssh-socket` |
>>> | Bitwarden | `~/.bitwarden-ssh-agent.sock` |
>>>
>>> Read which agent `ssh` will use from `ssh -G <any host>`, otherwise `SSH_AUTH_SOCK`, and mark it as in use. **(proposed)** `AgentKind` gains `Secretive`.
>>
>>> #### Verify:
>>> - Unit tests for the path matching.
>>> - Live with 1Password installed.
>
>> ### Feature: `keys list`
>>
>>> #### Implementation:
>>> the shared code over a `UnixStream` to the launchd socket.
>>
>>> #### Verify:
>>> - The shared unit tests on macOS.
>>> - Live: `ssh-add` a key, then check `keys list` shows it "in agent".
>>
>>> #### Also required by the definition:
>>> a hint when the agent may be locked. A locked agent lists no keys, so every file shows "not in agent".
>
>> ### Feature: `keys add`
>>
>>> #### On macOS:
>>> Apple's `ssh-add` can store the passphrase in Keychain.
>>
>>> #### Implementation:
>>> 1. The shared code. `SshAdd` runs `/usr/bin/ssh-add <private key>`, with `SSH_AUTH_SOCK` set to the launchd socket.
>>> 2. Add `--keychain`, which passes `--apple-use-keychain`, so the passphrase is stored and the key can be added again without typing it.
>>> 3. Add `keys add --keychain-load`, which passes `--apple-load-keychain`, to add every key whose passphrase is stored, for example after a restart.
>>
>>> #### Verify:
>>> - The shared unit tests, plus unit tests for the new options' command lines.
>>> - Live: add with `--keychain`, stop the agent, run `--keychain-load`, and confirm the key is back with no prompt.
>>
>>> #### Also required by the definition:
>>> - With no key, add the standard key files in `~/.ssh` that exist, and refuse when there are none, naming `sshepherd keys generate`.
>>> - Check for a terminal before running `ssh-add`, and fail at once without one.
>
>> ### Feature: `keys remove`
>>
>>> #### On macOS:
>>> removing a key from the agent leaves its Keychain entry.
>>
>>> #### Implementation:
>>> the shared code. The message after a remove says the Keychain entry stays, and that Keychain Access can delete it if wanted.
>>
>>> #### Verify:
>>> live: remove by file, by fingerprint, and with `--all`.
>
>> ### Feature: `keys lock`, `keys unlock`
>>
>>> #### On macOS:
>>> Apple's `ssh-agent` is OpenSSH's, and should support locking **(to verify)**.
>>
>>> #### Implementation:
>>> the shared code. `rpassword` reads from `/dev/tty`. The passphrase is wiped with `zeroize`. With no terminal, both fail at once.
>>
>>> #### Verify:
>>> live at a terminal: lock, list, unlock with a wrong passphrase, then unlock with the right one.
>
>> ### Feature: `keys generate`
>>
>>> #### Implementation:
>>> the shared code, with `/usr/bin/ssh-keygen` by full path. `~/.ssh` is made with mode 0700 if it's missing.
>>
>>> #### Verify:
>>> - The shared unit tests on macOS.
>>> - Live: make a key, check with `stat -f %Lp` that the folder is 700 and the private key 600, then `ssh -i <key>` accepts it.
>
>> ### Feature: `keys add-new`
>>
>>> #### Implementation:
>>> the shared code. Check that the agent is running, make the key, then add it. Add `--keychain` here too, passed on to the add step.
>>
>>> #### Verify:
>>> live: make and add a throwaway key, with and without `--keychain`.
>
>> ### Feature: Keychain support
>>
>>> #### Summary:
>>> Covered by `keys add --keychain`, `keys add --keychain-load`, `keys add-new --keychain`, and `config`'s Keychain options. macOS only.
>
>> ### Feature: `config`
>>
>>> #### On macOS:
>>> Apple's `ssh` reads two extra options: `UseKeychain`, and `AddKeysToAgent`, which is standard OpenSSH.
>>
>>> #### Implementation:
>>> 1. The managed block between marker comments at the top of `~/.ssh/config`, as on Linux. It holds `IdentityAgent` only when the user picks an agent other than the launchd one, for example 1Password.
>>> 2. With `--keychain`, add `UseKeychain yes` and `AddKeysToAgent yes`, so a key used by `ssh` is added to the agent with its passphrase taken from Keychain.
>>> 3. Mode 0600 on a new file, and `--dry-run`.
>>
>>> #### Verify:
>>> - Unit tests for the block.
>>> - Live: after `config --keychain`, `ssh` to a host adds the key with no prompt.
>
>> ### Feature: `env`
>>
>>> #### On macOS:
>>> launchd already sets `SSH_AUTH_SOCK` for GUI apps and for Terminal. `env` matters for an `ssh` started outside the session, for example over SSH into the Mac, or under tmux.
>>
>>> #### Implementation:
>>> the same output as Linux for bash, zsh, fish and PowerShell. The socket comes from `launchctl getenv SSH_AUTH_SOCK`. zsh is macOS's default shell, so it's the default when `$SHELL` isn't set.
>>
>>> #### Verify:
>>> - Unit tests for each shell.
>>> - Live: in a tmux session, `eval "$(sshepherd env)"`, then `ssh-add -l`.
>
>> ### Feature: `sudo-env`
>>
>>> #### On macOS:
>>> the same as Linux:
>>> 1. Print `sudo --preserve-env=SSH_AUTH_SOCK …` and `Defaults env_keep += "SSH_AUTH_SOCK"`.
>>> 2. With `--install --elevate`, validate with `visudo -cf`, then install to `/etc/sudoers.d/ssh-agent`, mode 0440. Check that macOS's `/etc/sudoers` includes `/etc/sudoers.d` **(to verify)**.
>>
>>> #### Verify:
>>> live: `sudo ssh-add -l` lists the user's keys after installing.
>
>> ### Feature: Bridge mode
>>
>>> #### On macOS:
>>> not needed. Every macOS SSH client uses a Unix socket.
>
>> ### Feature: Continuous integration
>>
>>> #### Implementation:
>>> a GitHub Actions `macos-latest` job that runs `just confidence`. A hosted runner may have no GUI session, so the launchd agent may be missing **(to verify)**. If so, start a plain `ssh-agent -a <socket>` for the key commands' live checks, and leave the launchd commands to manual testing on a real Mac. Build release binaries for Apple silicon and Intel.
>
>> ### Feature: Platform README (`README_macos.md`)
>>
>>> #### Not written:
>>> It will cover, **(proposed)**:
>>> - the agent that's already there
>>> - `status`
>>> - making and adding a key, with `--keychain`
>>> - `config --keychain`
>>> - 1Password and Secretive
>>> - Homebrew's OpenSSH and why sshepherd uses `/usr/bin`
>>> - `sudo-env`

## Order of work on macOS

1. Compile on macOS, and make `SystemProgram` use `/usr/bin`.
2. `status`, from `launchctl print` and `getenv`.
3. Run the key commands live against the launchd agent.
4. Keychain support: `keys add --keychain` and `--keychain-load`.
5. `start`, `stop`, `enable`, `disable` and `autostart`.
6. `config` (with `--keychain`) and `env`.
7. Other-agent detection, and the conflict warnings.
8. CI on `macos-latest`.
9. `--elevate`, `sudo-env` and `setup`.
10. `README_macos.md`.
