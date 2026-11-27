# sshepherd on Windows: implementation plan

This plan covers every sshepherd feature on Windows. For each one it gives how Windows handles that thing, how sshepherd implements it, what's built and verified, and the steps left. The goals, shared design and order across platforms are in [PLAN.md](PLAN.md).

Facts checked on this machine say so. Facts that come from a source link to it.

## How Windows handles the agent

| | |
|---|---|
| **Agent** | The Windows service `ssh-agent` ("OpenSSH Authentication Agent"), part of the OpenSSH Client optional feature, at `%SystemRoot%\System32\OpenSSH\ssh-agent.exe` (checked on this machine with `sc qc ssh-agent`). Disabled by default ([Win32-OpenSSH #1133](https://github.com/PowerShell/Win32-OpenSSH/issues/1133)) |
| **Runs as** | LocalSystem (checked with `sc qc ssh-agent`). It stores each user's keys in that user's own registry hive, so each user SID has a separate key store ([keyagent-request.c](https://raw.githubusercontent.com/PowerShell/openssh-portable/latestw_all/contrib/win32/win32compat/ssh-agent/keyagent-request.c)) |
| **Transport** | The named pipe `\\.\pipe\openssh-ssh-agent` (checked on this machine: `sshepherd status` reports it) |
| **How clients find it** | The fixed pipe name, or a pipe named in `SSH_AUTH_SOCK`. Verified on this machine: with `SSH_AUTH_SOCK` naming a pipe that doesn't exist, `ssh-add -l` fails; naming the real pipe, it works |
| **Key lifetime** | Kept across reboots. Each key is stored in the user's registry hive, with its private part encrypted by DPAPI (`CryptProtectData`). Removing a key deletes it from the registry ([keyagent-request.c](https://raw.githubusercontent.com/PowerShell/openssh-portable/latestw_all/contrib/win32/win32compat/ssh-agent/keyagent-request.c)) |
| **Service permissions (SDDL)** | Checked with `sc sdshow ssh-agent`: Authenticated Users (AU) can start it (RP); interactive users (IU) can only query it; stopping (WP) and changing its configuration (DC) need Administrators (BA) |
| **OpenSSH programs** | `ssh.exe`, `ssh-add.exe` and `ssh-keygen.exe` in `%SystemRoot%\System32\OpenSSH` (checked on this machine) |
| **Other agents** | Git for Windows ships its own MSYS `ssh`, `ssh-add` and `ssh-agent`, which use an emulated Unix socket and can't reach the Windows agent (verified for `ssh-add`). Pageant has its own protocol. 1Password's and Bitwarden's agents serve `\\.\pipe\openssh-ssh-agent` themselves, and need the Windows service stopped to do it ([1Password](https://1password.community/discussion/144482/feature-request-disable-windows-ssh-agent-service-when-enabling-1pass-ssh-agent), [Bitwarden](https://community.bitwarden.com/t/cannot-disable-ssh-agent/80176)). WSL can't see the named pipe without a relay such as [npiperelay](https://github.com/jstarks/npiperelay) |

## Progress overview

| Feature | Built | Verified | Next step |
|---|---|---|---|
| [`status`](#feature-status) | Yes | Run live, on a running agent | Run live on a stopped and a disabled agent |
| [`start`](#feature-start) | Yes | Run live, on a running agent | Run live from a stopped agent |
| [`stop`](#feature-stop) | Yes | Refusal without admin run live | Run live with `--elevate` |
| [`enable`, `disable`](#feature-enable-disable) | Yes | No-change and refusal cases run live | Run live with `--elevate` |
| [`autostart`](#feature-autostart) | Yes | No-change and refusal cases run live | Run live with `--elevate` |
| [`--elevate`](#feature---elevate) | Yes | Unit tests for the command line only | Run live: the prompt, the output, the exit code, and declining |
| [`setup`](#feature-setup) | No | No | Build: the three changes, listed before elevating, and `--dry-run` |
| [Other-agent detection](#feature-other-agent-detection) | Yes | Run live with the native agent and a stand-in Git for Windows socket | Run live with Pageant, Git Bash's `ssh-agent` and 1Password |
| [`keys list`](#feature-keys-list) | Yes | Run live with no keys anywhere | Run live with keys |
| [`keys add`](#feature-keys-add) | Yes | Refusals run live | Add a real key live, at a console |
| [`keys remove`](#feature-keys-remove) | Yes | No-change cases run live | Remove real keys live |
| [`keys lock`, `keys unlock`](#feature-keys-lock-keys-unlock) | Yes | No-terminal refusals run live | Run live at a console, and confirm "doesn't support locking" |
| [`keys generate`](#feature-keys-generate) | Yes | Refusals run live | Make a real key live, at a console |
| [`keys add-new`](#feature-keys-add-new) | Yes | Refusals and help run live | Make and add a real key live, at a console |
| [`config`](#feature-config) | No | No | Build: say there's nothing to add |
| [`env`](#feature-env) | No | No | Build: say there's nothing to set |
| [`sudo-env`](#feature-sudo-env) | Not needed |  | Print that it isn't needed |
| [Bridge mode](#feature-bridge-mode) | No | No | Build: the WSL relay first |
| [Continuous integration](#feature-continuous-integration) | No | No | Add a `windows-latest` job |
| [Platform README (`README_win.md`)](#feature-platform-readme-readme_winmd) | No | No | Write it |

"Partly" means built, but not yet meeting its definition in [PLAN.md](PLAN.md#feature-definitions). The feature's section lists every gap.

`just confidence` passes on Windows with 121 unit tests (core 37, cli 56, platform 28), and `just check-cross` passes for Linux and macOS.

> ## Features
>
> Each feature must meet its definition in [PLAN.md](PLAN.md#feature-definitions), including the rules for every feature: say what happened, including when nothing needed changing; name the fix in every error; fail at once when a prompt has no terminal; and exit with 0 or 1 as the definition says. Where the built code doesn't yet, the feature's **Gaps from the definition** part lists every difference, and its **Progress** part starts by closing them.
>
> On Windows, the definitions' OS-specific message parts are:
> - **How to install the agent:** ``add the OpenSSH Client optional feature in Settings, under System, then Optional features`` (`INSTALL_HINT` in `crates/platform/src/backend/windows_backend.rs`)
> - **The disabled message** names ``sshepherd enable --elevate``, because `enable` needs admin on Windows.
> - **The native agent's `{kind}`:** ``the Windows ssh-agent service``
> - **`stop`** uses the keys-kept line. **`keys add` and `keys remove`** use the endings for an agent that keeps keys across restarts.
>
> These OS-specific parts are compiled only on Windows. On Linux and macOS the same commands print the shared part of each line alone, until their own plans word theirs.
>
> The two gaps every command had are closed:
> - An argument error exits with code 1, as every other error does. `--help` and `--version` exit with 0.
> - Errors print paths as Windows shows them, with no quotes and no doubled backslashes.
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
>>> - Then, from [other-agent detection](#feature-other-agent-detection), one ``also found: {kind} at {endpoint}`` line for each other agent, and ``ssh uses: {kind} at {endpoint}``. When that isn't the native agent, standard error gets ``warning: ssh uses {kind}, not the agent sshepherd manages``. When nothing answers where `ssh` looks, there's no agent to name, so neither line is printed; the definition gives no wording for that case.
>>> - When the agent isn't usable, a last line gives the next step (`next_step` in `crates/cli/src/commands/command.rs`): ``next: run `sshepherd enable --elevate` `` for a disabled agent, ``next: run `sshepherd start` `` for one that isn't running, and ``next:`` followed by the install wording above for a missing one.
>>
>>> #### Verified:
>>> unit tests for the state and start-type mapping, the next step, and the agents' names. Run live: "running (automatic) at `\\.\pipe\openssh-ssh-agent`", then "ssh uses: the Windows ssh-agent service at `\\.\pipe\openssh-ssh-agent`", with no next step.
>>
>>> #### Progress:
>>> 1. Run it live on a stopped agent and on a disabled one, and check the next step.
>
>> ### Feature: `start`
>>
>>> #### On Windows:
>>> the service starts on request. Authenticated Users have start rights, so no admin is needed. A disabled service can't be started.
>>
>>> #### Implementation (built):
>>> 1. Read the status first (`start` in `crates/cli/src/commands/command.rs`):
>>>    - An agent that's already running gives ``the SSH agent is already running at {endpoint}``.
>>>    - A missing agent gives the shared not-installed message, and a disabled one the disabled message, before anything is started.
>>> 2. Open the service with start and query rights, then start it.
>>> 3. Results:
>>>    - Already running counts as success.
>>>    - `ERROR_SERVICE_DISABLED` gives `ServiceDisabled`, which the CLI shows as "the SSH agent is disabled; run `sshepherd enable --elevate` first".
>>>    - `ERROR_ACCESS_DENIED` gives `AccessDenied`, which the CLI shows as a hint to add `--elevate`.
>>>    - A missing service gives `ServiceMissing`, which the CLI shows as the shared not-installed message.
>>> 4. Wait while the service is start-pending, following Microsoft's "Starting a Service" sample:
>>>    - Poll every wait hint ÷ 10, kept between 1 and 10 seconds.
>>>    - Give up with `ServiceStalled` once the checkpoint hasn't advanced for longer than the wait hint. The CLI shows it as ``the SSH agent stopped making progress while starting``.
>>> 5. On success, print ``started the SSH agent at {endpoint}``.
>>
>>> #### Verified:
>>> live, on a running agent: "the SSH agent is already running at `\\.\pipe\openssh-ssh-agent`". Unit tests for the poll interval, and for turning a missing service and a stalled start into the definition's messages.
>>
>>> #### Progress:
>>> 1. Run it live from a stopped agent.
>
>> ### Feature: `stop`
>>
>>> #### On Windows:
>>> stopping needs admin with the default SDDL. The keys stay in the registry and come back on the next start.
>>
>>> #### Implementation (built):
>>> 1. Read the status first. A missing agent gives the shared not-installed message, and one that's already stopped gives ``the SSH agent is already stopped``.
>>> 2. Open the service with stop and query rights, then stop it.
>>> 3. Results:
>>>    - Already stopped counts as success.
>>>    - Access denied gives the `--elevate` hint.
>>> 4. Wait while it's stop-pending, as `start` does. A stall gives ``the SSH agent stopped making progress while stopping``.
>>> 5. On success, print ``stopped the SSH agent; its keys are kept, and come back when it starts``.
>>
>>> #### Verified:
>>> unit tests for turning a stalled stop into the definition's message. Run live without admin: "stop needs administrator rights; run it again with --elevate".
>>
>>> #### Progress:
>>> 1. Run `sshepherd stop --elevate` live, then `sshepherd start`, and confirm the keys come back.
>>> 2. Once `setup` exists, run `stop` without `--elevate`.
>
>> ### Feature: `enable`, `disable`
>>
>>> #### On Windows:
>>> the start type is Disabled, Manual (`OnDemand`) or Automatic (`AutoStart`). Changing it needs admin.
>>
>>> #### Implementation (built):
>>> - **Both** read the status first. A missing agent gives the shared not-installed message.
>>> - **`enable`:** turns Disabled into Manual, and prints ``enabled the SSH agent; `sshepherd start` starts it``. It leaves Manual or Automatic alone, printing ``the SSH agent is already enabled``. It doesn't start the agent.
>>> - **`disable`:** sets Disabled, and prints ``disabled the SSH agent``, or ``the SSH agent is already disabled``. A running agent keeps running until stopped, and the line then ends ``; it keeps running until `sshepherd stop` stops it``.
>>> - **How the start type changes:** through `ChangeServiceConfigW` directly, with null pointers and `SERVICE_NO_CHANGE` for everything else. `windows-service`'s `change_config` would rewrite the whole configuration, including the executable path.
>>> - **Access denied** gives the `--elevate` hint.
>>
>>> #### Verified:
>>> live without admin, on this machine's enabled agent: `enable` says "the SSH agent is already enabled", and `disable` says "disable needs administrator rights; run it again with --elevate".
>>
>>> #### Progress:
>>> 1. Run `enable --elevate` and `disable --elevate` live, checking each with `sc qc ssh-agent`, then restore the original start type.
>
>> ### Feature: `autostart`
>>
>>> #### On Windows:
>>> Automatic starts the service at boot; Manual starts it only when asked.
>>
>>> #### Implementation (built):
>>> switches between `AutoStart` and `OnDemand`. It reads the status first: a missing agent gives the shared not-installed message, and a disabled one the disabled message, so the user is told to run `enable` first. A choice that's already set gives ``the SSH agent already starts by itself`` or ``the SSH agent already starts only when asked``, with no admin needed. Otherwise it needs admin, and prints ``turned autostart on: the SSH agent now starts by itself`` or ``turned autostart off: the SSH agent now starts only when asked``.
>>
>>> #### Verified:
>>> live without admin, on this machine's automatic agent: `autostart on` says "the SSH agent already starts by itself", and `autostart off` says "autostart needs administrator rights; run it again with --elevate".
>>
>>> #### Progress:
>>> 1. Run `autostart on --elevate` and `autostart off --elevate` live, checking each with `sc qc ssh-agent`.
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
>>> Windows 11's built-in `sudo` exists only from version 24H2, and only once the user switches it on in Settings, under System, then Advanced ([Sudo for Windows](https://learn.microsoft.com/en-us/windows/advanced-settings/sudo/)). So sshepherd doesn't depend on it.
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
>>> `setup` makes three changes, which its messages name with these words for `{change}`:
>>> - ``enable the SSH agent``: turn Disabled into Manual, as `enable` does
>>> - ``start the SSH agent at boot``: set Automatic, as `autostart on` does
>>> - ``let you stop the SSH agent without administrator rights``: add an ACE granting the current user's SID stop rights (WP), alongside the existing start rights
>>>
>>> Steps:
>>> 1. Read the start type, and the descriptor with `QueryServiceObjectSecurity`, converted to SDDL.
>>> 2. Before asking for admin rights, list the three changes, saying which are already in place.
>>> 3. With `--dry-run`, stop there.
>>> 4. Without `--elevate`, stop there too, with the shared needs-admin message.
>>> 5. With `--elevate`, relaunch through UAC as `--elevate` does. The elevated copy makes each change not already in place: the start type through `ChangeServiceConfigW`, as `enable` and `autostart` do, and the descriptor with `SetServiceObjectSecurity`, the same thing `sc sdset` does.
>>> 6. A change already in place is left alone, so running `setup` again changes nothing.
>>
>>> #### Verify:
>>> - Unit tests for the SDDL edit: adding, and already present. Unit tests for the list of changes, each in place or not.
>>> - Live: run `setup --elevate`, then `stop` and `start` without `--elevate`. Check each step with `sc sdshow ssh-agent`, then restore the original descriptor with `sc sdset`.
>
>> ### Feature: Other-agent detection
>>
>>> #### On Windows:
>>> several agents can be present, and some take over the native pipe.
>>
>>> #### Implementation (built) (`crates/platform/src/backend/windows_detection.rs`):
>>> `WindowsBackend::detect` reports each agent as a `DetectedAgent`: its `AgentKind`, its endpoint, whether it answered, whether `ssh` uses it, and, for a program no kind names, its file name. It never changes, stops or takes over an agent.
>>> 1. **The native pipe:** open `\\.\pipe\openssh-ssh-agent`, and name its server with `GetNamedPipeServerProcessId`. The native service's own process, from the service's status, is the native agent. Any other process is named by its program, read with `QueryFullProcessImageNameW`: `1Password.exe`, `Bitwarden.exe`, `Pageant.exe`, the System32 `ssh-agent.exe`, an `ssh-agent.exe` under a `Git` folder, or else its file name. A server that can't be named is taken to be the native service while the service is running. Checked on this machine: the pipe's server process is the service's process.
>>> 2. **Pageant:** every pipe in `\\.\pipe\` whose name starts `pageant.`. Since PuTTY 0.75 it serves a pipe whose name comes from the user rather than being fixed ([PuTTY](https://putty.cs.utah.edu/wishlist/pageant-named-pipe.html)). Pageant's window, which older clients use ([pageant.c](https://sources.debian.org/src/putty/0.83-3/windows/pageant.c)), has no endpoint to report, so it isn't looked for.
>>> 3. **Git for Windows' agent:** its emulated Unix sockets, the `agent.*` files in `ssh-*` folders in the temporary folder that Git maps `/tmp` to. Each file starts `!<socket >` and names a port on this machine. A socket whose port doesn't accept a connection is left out, because the files outlive their agent.
>>> 4. **Where `ssh` looks:** `IdentityAgent`, as `ssh -G sshepherd.invalid` prints it, then `SSH_AUTH_SOCK`, then the native pipe. An `IdentityAgent` of `none` means no agent. A pipe or socket found there that steps 1 to 3 didn't find is checked and reported too, such as an agent pipe named in `SSH_AUTH_SOCK`. The agent at that endpoint is marked as the one `ssh` uses.
>>> 5. `AgentKind` gains two kinds: `GitForWindows`, shown as ``Git for Windows' ssh-agent``, and `Other`, shown by its program's file name, or ``an unknown program``. `status` lists the agents and warns about conflicts.
>>
>>> #### Verified:
>>> - Unit tests for where `ssh` looks, telling pipes from socket files, comparing endpoints, reading an emulated socket's port, and naming each program's kind.
>>> - Live on this machine: the native agent on its pipe. With `SSH_AUTH_SOCK` naming a stand-in Git for Windows socket whose port was listening, `status` printed it under "also found" and "ssh uses", with the warning. With `SSH_AUTH_SOCK` naming a pipe nobody serves, it named no agent.
>>
>>> #### Progress:
>>> 1. Live, with Pageant, Git Bash's `ssh-agent` and 1Password installed in turn.
>
>> ### Feature: `keys list`
>>
>>> #### On Windows:
>>> the agent answers over the pipe. Key files live in `%USERPROFILE%\.ssh`.
>>
>>> #### Implementation (built):
>>> 1. Read every `.pub` in `~/.ssh` (`KeyFileScan`). The home folder comes from `std::env::home_dir`. A missing folder gives an empty scan.
>>> 2. Ask the agent for its keys (`SSH_AGENTC_REQUEST_IDENTITIES`) over the pipe, opened as a file.
>>> 3. Merge the two by fingerprint. Rows read "in agent" or "not in agent". A key the agent holds with no file is marked "(no matching key file)".
>>> 4. Report problems after the list, on standard error, without stopping it: an unknown home folder, an unreadable `.pub`, or an agent that isn't running.
>>> 5. When the agent is running and lists no keys but key files exist, note on standard error: ``note: the SSH agent lists no keys; if it's locked, `sshepherd keys unlock` unlocks it``.
>>
>>> #### Verified:
>>> unit tests for the protocol, scan and merge. Live with no keys anywhere: "no keys in the SSH agent, and no public key files in C:\Users\…\.ssh".
>>
>>> #### Progress:
>>> 1. Run it live with a key file present and an empty agent, and check the note.
>>> 2. Run it live with a key file present and a key in the agent.
>
>> ### Feature: `keys add`
>>
>>> #### On Windows:
>>> `ssh-add.exe` in System32 decrypts the key and sends it to the agent. The agent stores it in the user's registry hive, so it survives restarts ([keyagent-request.c](https://raw.githubusercontent.com/PowerShell/openssh-portable/latestw_all/contrib/win32/win32compat/ssh-agent/keyagent-request.c)).
>>
>>> #### Implementation (built):
>>> 1. Check that the agent is running.
>>> 2. Find the private key from a file, its `.pub`, or a fingerprint of a key in `~/.ssh` (`KeyArgument::private_key`). With no key named, take the standard files in `~/.ssh` that exist, in the order `id_ed25519`, `id_ecdsa`, `id_rsa` (`standard_keys`). When none is there, give ``no standard key files in {folder}; `sshepherd keys generate` makes one``.
>>> 3. For each key: if the `.pub` is there and the agent already holds that key, print "the SSH agent already holds {key}" and go on to the next.
>>> 4. Otherwise check that standard input is a terminal, and fail at once with ``keys add needs a terminal to ask for a passphrase`` if it isn't. Then run `%SystemRoot%\System32\OpenSSH\ssh-add.exe <private key>` with `SSH_AUTH_SOCK=\\.\pipe\openssh-ssh-agent` (`SshAdd`). `ssh-add` asks for the passphrase.
>>> 5. List the agent's keys again, and print ``added {key}; the agent keeps it until `sshepherd keys remove` removes it``. A key with no `.pub` is found as the one the agent didn't hold before.
>>> 6. If `ssh-add` fails, give ``ssh-add stopped with {status}; its message above says why, and `sshepherd keys add {path}` tries again``. With several standard keys, it stops at the first one that fails.
>>
>>> #### Verified:
>>> - Unit tests for finding the private key, finding the standard key files in their order, and building the command line.
>>> - Live refusals: a missing file, a `.pub` with no private key, a fingerprint with no key file, and no key named with no standard key files in `~/.ssh`.
>>> - Read-only check that `ssh-add` honours `SSH_AUTH_SOCK`.
>>
>>> #### Progress:
>>> 1. Add a throwaway key live at a console, then check `keys list` shows it "in agent".
>>> 2. Add it again, and confirm "already holds" with no passphrase prompt.
>>> 3. Remove it, then run `keys add` with no key, with the throwaway key saved as `id_ed25519`.
>
>> ### Feature: `keys remove`
>>
>>> #### On Windows:
>>> removal is permanent, because the agent deletes the key from the registry ([keyagent-request.c](https://raw.githubusercontent.com/PowerShell/openssh-portable/latestw_all/contrib/win32/win32compat/ssh-agent/keyagent-request.c)).
>>
>>> #### Implementation (built):
>>> 1. Check that the agent is running.
>>> 2. **One key:** find its fingerprint, reading a file through its `.pub`. List the agent's keys; a key it doesn't hold gives "the SSH agent does not hold {fingerprint}; `sshepherd keys list` shows the keys it does". Otherwise send `SSH_AGENTC_REMOVE_IDENTITY` with the key's blob, and print "removed {key}".
>>> 3. **`--all`:** send `SSH_AGENTC_REMOVE_ALL_IDENTITIES`, and print "removed every key from the SSH agent". Leaving out the key never removes everything, and `--all` with a key is rejected.
>>> 4. Both lines end ``; it won't come back when the agent restarts``, because the removal is permanent.
>>> 5. Key files are never touched.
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
>>> the Windows agent doesn't handle the lock and unlock messages. Its request dispatch has no case for them, so it closes the connection without replying ([connection.c](https://raw.githubusercontent.com/PowerShell/openssh-portable/latestw_all/contrib/win32/win32compat/ssh-agent/connection.c)).
>>
>>> #### Implementation (built):
>>> 1. Check that the agent is running, then that standard input is a terminal. Without one, fail at once with ``keys lock needs a terminal to ask for a passphrase``, or the same for `keys unlock`.
>>> 2. Read the passphrase from the console with `rpassword`, without showing it.
>>>    - `lock` asks twice ("Passphrase to lock the SSH agent:", then "Type it again:"), and refuses an empty passphrase or two that differ.
>>>    - `unlock` asks once.
>>> 3. Send `SSH_AGENTC_LOCK` or `SSH_AGENTC_UNLOCK`.
>>> 4. The passphrase lives in `zeroize` buffers, including the copy built to send it, so its memory is wiped after use.
>>> 5. A refusal becomes an error with the likely reasons, in the definitions' words:
>>>    - for `lock`: it's already locked, or doesn't allow locking
>>>    - for `unlock`: a wrong passphrase, or it wasn't locked, and that `sshepherd keys unlock` tries again
>>> 6. An agent that closes the connection instead of replying, as the Windows agent does, gives ``the SSH agent doesn't support locking`` (`is_closed_without_reply`). A closed connection reaches sshepherd as an end of file or a broken pipe.
>>
>>> #### Verified:
>>> unit tests for the requests, the refusals, the passphrase checks, and telling a closed connection from a refusal. Live without a terminal: both fail at once with the no-terminal message.
>>
>>> #### Progress:
>>> 1. Live at a console: run `keys lock` and `keys unlock`, and confirm both say ``the SSH agent doesn't support locking``. That also confirms how the Windows agent's closed connection reaches sshepherd.
>
>> ### Feature: `keys generate`
>>
>>> #### On Windows:
>>> `ssh-keygen.exe` in System32 makes the pair. It's expected to set NTFS permissions on the private key that only the user, SYSTEM and Administrators can read; Progress step 3 checks it. Git for Windows' `ssh-keygen` may come first on the `PATH`. sshepherd uses the System32 OpenSSH programs throughout, because Git for Windows' `ssh-add` can't reach the Windows agent, so how Git's `ssh-keygen` sets permissions doesn't change anything.
>>
>>> #### Implementation (built):
>>> 1. **Where the key goes** (`NewKeyPath`):
>>>    - A plain name goes in `%USERPROFILE%\.ssh`.
>>>    - A path is used as given.
>>>    - With no name, the key gets the usual name for its type: `id_ed25519`, `id_rsa` or `id_ecdsa`.
>>>    - A name ending in `.pub` is refused.
>>> 2. **Never write over a file:** refuse if either file of the pair exists.
>>> 3. **Check for a terminal:** without one, fail at once with ``keys generate needs a terminal to ask for a passphrase``, before anything is made.
>>> 4. **Make the key:** create `.ssh` if it's missing, then run `%SystemRoot%\System32\OpenSSH\ssh-keygen.exe -t <type> -f <path> [-C <comment>]` by full path (`SshKeygen`). It asks for the passphrase.
>>> 5. **Report:** read the new `.pub`, then print "created {key}", without the comment when there's none, "private key, keep it secret: {path}", "public key, give it to servers and sites such as GitHub: {path}" and ``next: run `sshepherd keys add {path}` ``.
>>
>>> #### Verified:
>>> unit tests for the path rules and the command line. Live: the `.pub` refusal and the existing-file refusal. Live without a terminal: refused before anything was made.
>>
>>> #### Progress:
>>> 1. Live at a console: make a throwaway key, and check its permissions with `icacls`. Only the user, SYSTEM and Administrators should have access.
>
>> ### Feature: `keys add-new`
>>
>>> #### On Windows:
>>> the same as `generate`, then `keys add`.
>>
>>> #### Implementation (built):
>>> 1. Check that the agent is running, then that there's a terminal, before making anything.
>>> 2. Make the key as `generate` does, with all of its messages. Both share `NewKeyArguments`.
>>> 3. Add it as `keys add` does, printing its added line. The passphrase is typed twice: once for `ssh-keygen`, then once for `ssh-add`. The help says why.
>>> 4. If the add fails, the key stays, and the error gives the `sshepherd keys add <path>` command.
>>
>>> #### Verified:
>>> unit tests for argument parsing and the "made but not added" message. Live: the help text and the existing-file refusal.
>>
>>> #### Progress:
>>> 1. Live at a console, make and add a throwaway key, check `keys list`, then remove it.
>
>> ### Feature: `config`
>>
>>> #### On Windows:
>>> the Windows `ssh` finds the agent through the fixed pipe, so it needs no `IdentityAgent`.
>>
>>> #### Implementation (not built):
>>> 1. Print the definition's ``nothing to add: ssh already finds the SSH agent``, and write nothing.
>>
>>> #### Verify:
>>> - A unit test that `config` on Windows writes nothing.
>>> - Live: `%USERPROFILE%\.ssh\config` is unchanged after `config`.
>
>> ### Feature: `env`
>>
>>> #### On Windows:
>>> the Windows `ssh` needs no environment variable. MSYS programs in Git Bash can't use the named pipe at all.
>>
>>> #### Implementation (not built):
>>> - **Every shell:** print the definition's ``nothing to set: ssh finds the SSH agent without SSH_AUTH_SOCK`` on standard error, and nothing to evaluate.
>>> - **Git Bash:** also print ``note: Git Bash's own ssh can't use the Windows SSH agent`` on standard error, until bridge mode exists.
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
>>> The `ssh-agent` service ships disabled, so the job first runs `Set-Service -Name ssh-agent -StartupType Manual` and `Start-Service ssh-agent`, as other Windows CI setups do ([write-up](https://maroontress.github.io/GitHub-Actions-and-Dungeons/ssh-agent-on-windows.html)). Then it runs the key commands against the agent, with a key that has no passphrase, so they're verified on every change. Build a release binary as an artifact.
>>>
>>> Open point: `keys add`, `keys generate` and `keys add-new` refuse when standard input isn't a terminal, even for a key with no passphrase, because sshepherd can't tell whether a key has one without reading the private key. A CI runner has no terminal, so the job has to give those commands one, or run `ssh-add` and `ssh-keygen` directly.
>
>> ### Feature: Platform README (`README_win.md`)
>>
>>> #### Not written:
>>> It covers what the [Platform READMEs definition](PLAN.md#feature-platform-readmes) lists, for Windows:
>>> - installing the OpenSSH Client feature
>>> - `enable --elevate`, `start` and `setup --elevate`
>>> - making and adding a key
>>> - that the Windows `ssh` finds the agent with no setup
>>> - why Git Bash's `ssh-add` can't see the agent, and to use `C:\Windows\System32\OpenSSH\ssh-add.exe`
>>> - WSL
>>>
>>> It's the first README to be written.

## Order of work on Windows

This follows the milestones in [PLAN.md's order of work](PLAN.md#order-of-work).

Milestone 2, the Windows agent:

1. Close every gap from the definitions that the feature sections list, including the two every command shares. Done.
2. Run every built command live at a console, with a throwaway key: the admin commands with `--elevate`, then add, list, remove, lock, unlock, generate and add-new. Record the results in the progress overview.
3. Build `setup`.
4. Build other-agent detection, and list other agents in `status`. Built, which closed `status`'s last gap. It still needs running live with each other agent installed.
5. Write `README_win.md`.

Then, after milestone 3 (macOS and Linux):

6. Build `config` and `env` (milestone 4).
7. CI on `windows-latest` (milestone 6).
8. Bridge mode (milestone 7).
