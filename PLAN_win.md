# sshepherd on Windows: implementation plan

This plan covers every sshepherd feature on Windows. For each one it gives how Windows handles that thing, how sshepherd implements it, what's built and verified, and the steps left. The goals, shared design and order across platforms are in [PLAN.md](PLAN.md).

Facts marked **(to verify)** haven't been checked on a real Windows machine yet.

## How Windows handles the agent

| | |
|---|---|
| **Agent** | The Windows service `ssh-agent` ("OpenSSH Authentication Agent"), part of the OpenSSH Client optional feature. Disabled by default |
| **Runs as** | LocalSystem, keeping a separate key store for each user SID |
| **Transport** | The named pipe `\\.\pipe\openssh-ssh-agent` |
| **How clients find it** | The fixed pipe name, or a pipe named in `SSH_AUTH_SOCK`. Verified on this machine: with `SSH_AUTH_SOCK` naming a pipe that doesn't exist, `ssh-add -l` fails; naming the real pipe, it works |
| **Key lifetime** | Kept across reboots, stored DPAPI-encrypted in the registry |
| **Service permissions (SDDL)** | Authenticated Users (AU) can start it (RP), and nothing more. Stopping (WP) and changing its configuration (DC) need admin |
| **OpenSSH programs** | `ssh.exe`, `ssh-add.exe` and `ssh-keygen.exe` in `%SystemRoot%\System32\OpenSSH` |
| **Other agents** | Git for Windows ships its own MSYS `ssh`, `ssh-add` and `ssh-agent`, which use an emulated Unix socket and can't reach the Windows agent (verified for `ssh-add`). Pageant has its own protocol. 1Password and Bitwarden can serve `\\.\pipe\openssh-ssh-agent` themselves, in place of the service **(to verify)**. WSL can't see the named pipe without a relay such as npiperelay |

## Progress overview

| Feature | Built | Verified | Next step |
|---|---|---|---|
| [`status`](#feature-status) | Yes | Run live | List other agents once detection exists; say how to install a missing agent |
| [`start`](#feature-start) | Yes | Run live, on a running agent | Run live from a stopped agent |
| [`stop`](#feature-stop) | Yes | Unit tests only | Run live with `--elevate`; say what happened to the keys |
| [`enable`, `disable`](#feature-enable-disable) | Yes | Unit tests only | Run live with `--elevate` |
| [`autostart`](#feature-autostart) | Yes | Unit tests only | Run live with `--elevate` |
| [`--elevate`](#feature---elevate) | Yes | Unit tests for the command line only | Run live: the prompt, the output, the exit code, and declining |
| [`setup`](#feature-setup) | No | No | Build: the SDDL change, `--dry-run` and `--undo` |
| [Other-agent detection](#feature-other-agent-detection) | No | No | Build: the pipe's owner, Pageant, Git for Windows' agent |
| [`keys list`](#feature-keys-list) | Yes | Run live with no keys anywhere | Run live with keys; add the locked-agent hint |
| [`keys add`](#feature-keys-add) | Yes | Refusals run live | Add a real key live; then no-key defaults, `--lifetime`, `--confirm` |
| [`keys remove`](#feature-keys-remove) | Yes | No-change cases run live | Remove real keys live; check they stay gone after a restart |
| [`keys lock`, `keys unlock`](#feature-keys-lock-keys-unlock) | Yes | Unit tests only | Run live at a console; find out whether the agent supports locking |
| [`keys generate`](#feature-keys-generate) | Yes | Refusals run live | Make a real key live; check its permissions with `icacls` |
| [`keys add-new`](#feature-keys-add-new) | Yes | Refusal and help run live | Make and add a real key live |
| [`config`](#feature-config) | No | No | Build: the managed block and Git's `core.sshCommand` |
| [`env`](#feature-env) | No | No | Build |
| [`sudo-env`](#feature-sudo-env) | Not needed |  | Print that it isn't needed |
| [Bridge mode](#feature-bridge-mode) | No | No | Build: the WSL relay first |
| [Continuous integration](#feature-continuous-integration) | No | No | Add a `windows-latest` job |
| [Platform README (`README_win.md`)](#feature-platform-readme-readme_winmd) | No | No | Write it |

`just confidence` passes on Windows with 93 unit tests (core 37, cli 40, platform 16).

> ## Features
>
>> ### Feature: `status`
>>
>>> #### On Windows:
>>> the Service Control Manager reports the service's state (stopped, start pending, running, stop pending) and start type (disabled, on demand, auto).
>>
>>> #### Implementation (built):
>>> - `WindowsBackend::status` (`crates/platform/src/backend/windows_backend.rs`) opens `ssh-agent` with query rights. A missing service gives `AgentStatus::NotInstalled`.
>>> - The state maps to `AgentState`: running becomes `Running(\\.\pipe\openssh-ssh-agent)`, and the pending states become `Starting` or `Stopping`.
>>> - The start type maps to `StartupType`: `Disabled` stays Disabled, `OnDemand` becomes Manual, `AutoStart` becomes Automatic.
>>> - The CLI prints, for example, "running (automatic) at `\\.\pipe\openssh-ssh-agent`", "stopped (disabled)" or "not installed".
>>
>>> #### Verified:
>>> unit tests for the state and start-type mapping. Run live: "running (automatic) at `\\.\pipe\openssh-ssh-agent`".
>>
>>> #### Progress:
>>> 1. Once `detect` exists, list the other agents under the native one, and say which one `ssh` will use. See [`detect`](#detect-other-agents).
>>> 2. Make "not installed" name the fix: add the OpenSSH Client optional feature (Settings → System → Optional features).
>
>> ### Feature: `start`
>>
>>> #### On Windows:
>>> the service starts on request. Authenticated Users have start rights, so no admin is needed. A disabled service can't be started.
>>
>>> #### Implementation (built):
>>> 1. Open the service with start and query rights, then start it.
>>> 2. Results:
>>>    - Already running counts as success.
>>>    - `ERROR_SERVICE_DISABLED` gives `ServiceDisabled`, which the CLI shows as "the SSH agent is disabled; run `sshepherd enable --elevate` first".
>>>    - `ERROR_ACCESS_DENIED` gives `AccessDenied`, which the CLI shows as a hint to add `--elevate`.
>>> 3. Wait while the service is start-pending, following Microsoft's "Starting a Service" sample:
>>>    - Poll every wait hint ÷ 10, kept between 1 and 10 seconds.
>>>    - Give up with `ServiceStalled` once the checkpoint hasn't advanced for longer than the wait hint.
>>> 4. On success, print the endpoint.
>>
>>> #### Verified:
>>> live, on a running agent. Unit tests for the poll interval.
>>
>>> #### Progress:
>>> run it live from a stopped agent.
>
>> ### Feature: `stop`
>>
>>> #### On Windows:
>>> stopping needs admin with the default SDDL. The keys stay in the registry and come back on the next start.
>>
>>> #### Implementation (built):
>>> 1. Open the service with stop and query rights, then stop it.
>>> 2. Results:
>>>    - Already stopped counts as success.
>>>    - Access denied gives the `--elevate` hint.
>>> 3. Wait while it's stop-pending, as `start` does.
>>
>>> #### Verified:
>>> unit tests only.
>>
>>> #### Progress:
>>> 1. Run `sshepherd stop --elevate` live, then `sshepherd start`, and confirm the keys come back.
>>> 2. Once `setup` exists, run `stop` without `--elevate`.
>>> 3. Make the success message say the keys are kept and come back on the next start.
>
>> ### Feature: `enable`, `disable`
>>
>>> #### On Windows:
>>> the start type is Disabled, Manual (`OnDemand`) or Automatic (`AutoStart`). Changing it needs admin.
>>
>>> #### Implementation (built):
>>> - **`enable`:** turns Disabled into Manual, and leaves Manual or Automatic alone. It doesn't start the agent.
>>> - **`disable`:** sets Disabled. A running agent keeps running until stopped.
>>> - **How the start type changes:** through `ChangeServiceConfigW` directly, with null pointers and `SERVICE_NO_CHANGE` for everything else. `windows-service`'s `change_config` would rewrite the whole configuration, including the executable path.
>>> - **Access denied** gives the `--elevate` hint.
>>
>>> #### Verified:
>>> unit tests only.
>>
>>> #### Progress:
>>> run `enable --elevate` and `disable --elevate` live, checking each with `sc qc ssh-agent`, then restore the original start type.
>
>> ### Feature: `autostart`
>>
>>> #### On Windows:
>>> Automatic starts the service at boot; Manual starts it only when asked.
>>
>>> #### Implementation (built):
>>> switches between `AutoStart` and `OnDemand`. On a disabled service it refuses with `ServiceDisabled`, so the user is told to run `enable` first. It needs admin.
>>
>>> #### Verified:
>>> unit tests only.
>>
>>> #### Progress:
>>> run `autostart on --elevate` and `autostart off --elevate` live, checking each with `sc qc ssh-agent`.
>
>> ### Feature: `--elevate`
>>
>>> #### On Windows:
>>> UAC raises a process to admin. An elevated process can't share the caller's console by default.
>>
>>> #### Implementation (built) (`crates/cli/src/elevation/windows_elevation.rs`):
>>> 1. **Check:** `GetTokenInformation(TokenElevation)`. An elevated process just runs the command.
>>> 2. **Relaunch:**
>>>    - `ShellExecuteExW` with the verb `runas`, flags `SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC`, and `SW_HIDE`.
>>>    - The arguments are the same, plus `--attach-console <caller's process ID>`, quoted by Windows command-line rules.
>>>    - Declining the prompt (`ERROR_CANCELLED`) gives "the administrator prompt was declined".
>>> 3. **The child's output:** the elevated child calls `FreeConsole`, then `AttachConsole(parent)`. It opens `CONOUT$` and points standard output and error at it with `SetStdHandle`.
>>> 4. **Exit code:** the caller waits with `WaitForSingleObject`, then exits with the child's code from `GetExitCodeProcess`.
>>>
>>> Windows 11's built-in `sudo` is off by default, so sshepherd doesn't depend on it.
>>
>>> #### Verified:
>>> unit tests for the command-line quoting only.
>>
>>> #### Progress:
>>> 1. Run `sshepherd stop --elevate` live. Confirm the UAC prompt appears, the output lands in the same window, and the exit code passes through.
>>> 2. Decline the prompt, and confirm the error message.
>>> 3. Confirm that an elevated process sees the same keys as the user. It runs as the same user SID.
>
>> ### Feature: `setup`
>>
>>> #### On Windows:
>>> the service's security descriptor decides who may stop and configure it. Changing it needs admin once.
>>
>>> #### Implementation (not built):
>>> 1. Read the current descriptor with `QueryServiceObjectSecurity`, and convert it to SDDL.
>>> 2. Add an ACE granting the current user's SID stop rights (WP), alongside the existing start rights.
>>> 3. Show the before and after SDDL. Then, with `--elevate`, write it with `SetServiceObjectSecurity`, the same thing `sc sdset` does.
>>> 4. Make it idempotent: a descriptor that already has the ACE is left alone.
>>> 5. Offer `--dry-run`, which only shows the change.
>>> 6. Offer `setup --undo`, which removes the ACE.
>>> 7. Offer to run `enable` and `autostart on` in the same elevated step, so a new user gets one UAC prompt in all.
>>
>>> #### Verify:
>>> - Unit tests for the SDDL edit: adding, already present, and undo.
>>> - Live: run `setup --elevate`, then `stop` and `start` without `--elevate`, then `setup --undo --elevate`. Check each step with `sc sdshow ssh-agent`.
>
>> ### Feature: Other-agent detection
>>
>>> #### On Windows:
>>> several agents can be present, and some take over the native pipe.
>>
>>> #### Implementation (not built):
>>> `WindowsBackend::detect` returns nothing yet. Steps:
>>> 1. **Native:** the `ssh-agent` service, as `status` reads it.
>>> 2. **Pipe owner:** if `\\.\pipe\openssh-ssh-agent` answers while the service is stopped, another program serves it. Use `GetNamedPipeServerProcessId` to name the process, for example 1Password or Bitwarden **(to verify)**.
>>> 3. **Pageant:** its window or its named pipe **(to verify which)**.
>>> 4. **Git for Windows' MSYS agent:** a running `ssh-agent.exe` from the Git install, and `SSH_AUTH_SOCK` pointing at an MSYS socket path.
>>> 5. Report each as a `DetectedAgent` with its `AgentKind`. `status` lists them and warns about conflicts.
>>
>>> #### Verify:
>>> - Unit tests for mapping each finding to an `AgentKind`.
>>> - Live, with Pageant, Git Bash's `ssh-agent` and 1Password installed in turn.
>
>> ### Feature: `keys list`
>>
>>> #### On Windows:
>>> the agent answers over the pipe. Key files live in `%USERPROFILE%\.ssh`.
>>
>>> #### Implementation (built):
>>> 1. Read every `.pub` in `~/.ssh` (`KeyFileScan`). The home folder comes from `std::env::home_dir`. A missing folder gives an empty scan.
>>> 2. Ask the agent for its keys (`SSH_AGENTC_REQUEST_IDENTITIES`, 11) over the pipe, opened as a file.
>>> 3. Merge the two by fingerprint. Rows read "in agent" or "not in agent". A key the agent holds with no file is marked "(no matching key file)".
>>> 4. Report problems after the list, on standard error, without stopping it: an unknown home folder, an unreadable `.pub`, or an agent that isn't running.
>>
>>> #### Verified:
>>> unit tests for the protocol, scan and merge. Live with no keys anywhere: "no keys in the SSH agent, and no public key files in C:\Users\…\.ssh".
>>
>>> #### Progress:
>>> 1. Run it live with a key file present and a key in the agent.
>>> 2. Add a hint when the agent might be locked. A locked agent lists no keys, so every file shows "not in agent".
>
>> ### Feature: `keys add`
>>
>>> #### On Windows:
>>> `ssh-add.exe` in System32 decrypts the key and sends it to the agent. The agent stores it in the registry, so it survives restarts.
>>
>>> #### Implementation (built):
>>> 1. Check that the agent is running.
>>> 2. Find the private key from a file, its `.pub`, or a fingerprint of a key in `~/.ssh` (`KeyArgument::private_key`).
>>> 3. If the `.pub` is there and the agent already holds that key, print "the SSH agent already holds {key}" and stop.
>>> 4. Otherwise run `%SystemRoot%\System32\OpenSSH\ssh-add.exe <private key>` with `SSH_AUTH_SOCK=\\.\pipe\openssh-ssh-agent` (`SshAdd`). `ssh-add` asks for the passphrase.
>>> 5. If `ssh-add` fails, show `ProgramFailed`, which points to `ssh-add`'s own message above it.
>>
>>> #### Verified:
>>> - Unit tests for finding the private key and building the command line.
>>> - Live refusals: a missing file, a `.pub` with no private key, a fingerprint with no key file, and no argument.
>>> - Read-only check that `ssh-add` honours `SSH_AUTH_SOCK`.
>>
>>> #### Progress:
>>> 1. Add a throwaway key live, then check `keys list` shows it "in agent".
>>> 2. Add it again, and confirm "already holds" with no passphrase prompt.
>>> 3. Planned options:
>>>    - With no key, add the default keys, as plain `ssh-add` does.
>>>    - A key lifetime (`-t`), and confirm-on-use (`-c`) **(to verify that the Windows agent supports both)**.
>
>> ### Feature: `keys remove`
>>
>>> #### On Windows:
>>> removal is permanent, because the agent deletes the key from the registry.
>>
>>> #### Implementation (built):
>>> 1. Check that the agent is running.
>>> 2. **One key:** find its fingerprint, reading a file through its `.pub`. List the agent's keys; a key it doesn't hold gives "the SSH agent does not hold {fingerprint}; `sshepherd keys list` shows the keys it does". Otherwise send `SSH_AGENTC_REMOVE_IDENTITY` (18) with the key's blob, and print "removed {key}".
>>> 3. **`--all`:** send `SSH_AGENTC_REMOVE_ALL_IDENTITIES` (19), and print "removed every key from the SSH agent". Leaving out the key never removes everything, and `--all` with a key is rejected.
>>> 4. Key files are never touched.
>>
>>> #### Verified:
>>> unit tests for both requests and their replies. Live: a fingerprint the agent doesn't hold, a missing file, and no argument.
>>
>>> #### Progress:
>>> 1. Live: add a throwaway key, remove it by file, add it, remove it by fingerprint, add it, and remove everything with `--all`.
>>> 2. Restart the service, and confirm the removed keys don't come back.
>
>> ### Feature: `keys lock`, `keys unlock`
>>
>>> #### On Windows:
>>> the protocol has lock and unlock messages. Whether the Windows agent supports them is unknown **(to verify)**.
>>
>>> #### Implementation (built):
>>> 1. Check that the agent is running.
>>> 2. Read the passphrase from the console with `rpassword`, without showing it.
>>>    - `lock` asks twice ("Passphrase to lock the SSH agent:", then "Type it again:"), and refuses an empty passphrase or two that differ.
>>>    - `unlock` asks once.
>>> 3. Send `SSH_AGENTC_LOCK` (22) or `SSH_AGENTC_UNLOCK` (23).
>>> 4. The passphrase lives in `zeroize` buffers, including the copy built to send it, so its memory is wiped after use.
>>> 5. A refusal becomes an error with the likely reasons:
>>>    - for `lock`: it's already locked, or doesn't support locking
>>>    - for `unlock`: a wrong passphrase, or it wasn't locked
>>
>>> #### Verified:
>>> unit tests for the requests, the refusals, and the passphrase checks. Not run live; with no console, the prompt waits forever.
>>
>>> #### Progress:
>>> 1. Live at a console: lock, check `keys list` shows no keys, unlock with a wrong passphrase, then unlock with the right one.
>>> 2. If the Windows agent doesn't support locking, make `lock` say so plainly, and record it in the plan.
>>> 3. Decide what happens without a console. One option: fail at once with "needs a terminal" instead of waiting.
>
>> ### Feature: `keys generate`
>>
>>> #### On Windows:
>>> `ssh-keygen.exe` in System32 makes the pair and sets NTFS permissions on the private key. Git for Windows' `ssh-keygen` may come first on the `PATH`, and whether it sets the same permissions is **(to verify)**.
>>
>>> #### Implementation (built):
>>> 1. **Where the key goes** (`NewKeyPath`):
>>>    - A plain name goes in `%USERPROFILE%\.ssh`.
>>>    - A path is used as given.
>>>    - With no name, the key gets the usual name for its type: `id_ed25519`, `id_rsa` or `id_ecdsa`.
>>>    - A name ending in `.pub` is refused.
>>> 2. **Never write over a file:** refuse if either file of the pair exists, and create `.ssh` if it's missing.
>>> 3. **Make the key:** run `%SystemRoot%\System32\OpenSSH\ssh-keygen.exe -t <type> -f <path> [-C <comment>]` by full path (`SshKeygen`). It asks for the passphrase.
>>> 4. **Report:** read the new `.pub`, then print "created {fingerprint} {comment} ({type})", "private key, keep it secret: {path}" and "public key, give it to servers and sites such as GitHub: {path}".
>>
>>> #### Verified:
>>> unit tests for the path rules and the command line. Live: the `.pub` refusal and the existing-file refusal. `ssh-keygen` was reached, and waited for a passphrase.
>>
>>> #### Progress:
>>> 1. Live at a console: make a throwaway key, and check its permissions with `icacls`. Only the user, SYSTEM and Administrators should have access.
>>> 2. Check whether a key made by Git for Windows' `ssh-keygen` passes the Windows `ssh` permission check. That settles the reason for using the System32 copy.
>
>> ### Feature: `keys add-new`
>>
>>> #### On Windows:
>>> the same as `generate`, then `keys add`.
>>
>>> #### Implementation (built):
>>> 1. Check that the agent is running before making anything.
>>> 2. Make the key as `generate` does. Both share `NewKeyArguments`.
>>> 3. Add it as `keys add` does. The passphrase is typed twice: once for `ssh-keygen`, then once for `ssh-add`.
>>> 4. If the add fails, the key stays, and the error gives the `sshepherd keys add <path>` command.
>>
>>> #### Verified:
>>> unit tests for argument parsing and the "made but not added" message. Live: the help text and the existing-file refusal.
>>
>>> #### Progress:
>>> live at a console, make and add a throwaway key, check `keys list`, then remove it.
>
>> ### Feature: `config`
>>
>>> #### On Windows:
>>> the Windows `ssh` finds the agent through the fixed pipe, so it needs no `IdentityAgent`. The common problem is Git for Windows using its own MSYS `ssh`, which can't reach the Windows agent.
>>
>>> #### Implementation (not built):
>>> 1. Write a managed block between marker comments in `%USERPROFILE%\.ssh\config`, only if the user asks for an `IdentityAgent`. Leave the rest of the file alone.
>>> 2. Offer to point Git at the Windows `ssh` with `git config --global core.sshCommand C:/Windows/System32/OpenSSH/ssh.exe`, after showing the change.
>>> 3. Make both idempotent, with `--dry-run`.
>>
>>> #### Verify:
>>> - Unit tests for inserting and replacing the managed block.
>>> - Live: after `config`, `git ls-remote` over SSH from Git Bash uses a key held in the Windows agent.
>
>> ### Feature: `env`
>>
>>> #### On Windows:
>>> the Windows `ssh` needs no environment variable. MSYS programs in Git Bash can't use the named pipe at all.
>>
>>> #### Implementation (not built):
>>> - **PowerShell:** print `$env:SSH_AUTH_SOCK = '\\.\pipe\openssh-ssh-agent'` for scripts that want it set.
>>> - **Git Bash:** explain that the MSYS `ssh` can't use the Windows agent, and point to `config`'s `core.sshCommand` fix, or to bridge mode once it exists.
>>
>>> #### Verify:
>>> unit tests for the output of each shell.
>
>> ### Feature: `sudo-env`
>>
>>> #### On Windows:
>>> not needed. An elevated process runs as the same user SID and reaches the same agent through the fixed pipe. `runas /user:Other` runs as a different SID with its own key store, and that's correct. The command prints that it isn't needed on Windows.
>
>> ### Feature: Bridge mode
>>
>>> #### On Windows:
>>> this is where the bridge matters most. WSL, Git for Windows' MSYS `ssh` and Pageant clients can't reach the native agent.
>>
>>> #### Implementation (not built), in order:
>>> 1. **WSL:** a relay from a Unix socket inside WSL to `\\.\pipe\openssh-ssh-agent`, as npiperelay and `wsl-ssh-agent` do.
>>> 2. **MSYS:** serve Git for Windows' emulated socket from the same process.
>>> 3. **Pageant:** answer Pageant's protocol too.
>>>
>>> The relay passes agent messages through without reading keys. An agent of our own (`ssh-agent-lib`) comes only if relaying isn't enough. It would need zeroized memory, `mlock`, confirmation prompts and pipe access control.
>>
>>> #### Verify:
>>> live, from WSL and Git Bash, list and use keys held in the Windows agent.
>
>> ### Feature: Continuous integration
>>
>>> #### Implementation (not built):
>>> a GitHub Actions `windows-latest` job that runs `just confidence`.
>>>
>>> On a hosted runner, the `ssh-agent` service can be enabled and started **(to verify)**. If so, run the key commands against it, with a key that has no passphrase, so they're verified on every change. Build a release binary as an artifact.
>
>> ### Feature: Platform README (`README_win.md`)
>>
>>> #### Not written:
>>> It will cover:
>>> - installing the OpenSSH Client feature
>>> - `enable --elevate`, `start` and `setup --elevate`
>>> - making and adding a key
>>> - why Git Bash's `ssh-add` can't see the agent, and to use `C:\Windows\System32\OpenSSH\ssh-add.exe` or `config`'s Git fix
>>> - WSL
>>>
>>> It's the first README to be written.

## Order of work on Windows

1. Run every built command live at a console, with a throwaway key: the admin commands with `--elevate`, then add, list, remove, lock, unlock, generate and add-new. Record the results in this plan's status table.
2. Settle the two open questions: lock support, and Git for Windows' `ssh-keygen` permissions.
3. Build `setup`.
4. Build `detect`, and list other agents in `status`.
5. Write `README_win.md`.
6. Build `config` (with the Git `core.sshCommand` fix) and `env`.
7. Planned improvements: plain paths in errors, the locked-agent hint, `keys add` with no key, and `-t`/`-c`.
8. CI on `windows-latest`.
9. Bridge mode.
