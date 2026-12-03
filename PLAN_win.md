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
| [`status`](#feature-status) | Partly | Run live, on a running agent | Close its gap, then run live on a stopped and a disabled agent |
| [`start`](#feature-start) | Yes | Run live on a running agent, before the pipe wait and the note were added. Unit tests for the poll interval | Run [03. Start And Stop](docs/mdbook/src/manual-testing/03-start-and-stop/README.md) |
| [`stop`](#feature-stop) | Yes | Refusal without admin run live | Run live with `--elevate`, and without it after `setup` ([15. Setup](docs/mdbook/src/manual-testing/15-setup/README.md), test 04) |
| [`enable`, `disable`](#feature-enable-disable) | Yes | No-change and refusal cases run live | Run live with `--elevate` |
| [`autostart`](#feature-autostart) | Yes | No-change and refusal cases run live | Run live with `--elevate` |
| [`--elevate`](#feature---elevate) | Yes | Unit tests for the command line only | Run live: the prompt, the output, the exit code, and declining |
| [`setup`](#feature-setup) | Yes | Unit tests for the DACL check and edit, the SID check, each change's words, the `setup_stopped` and needs-admin messages, the relaunch arguments, and the list of changes printed only by the copy that isn't elevated | Run [15. Setup](docs/mdbook/src/manual-testing/15-setup/README.md) |
| [Other-agent detection](#feature-other-agent-detection) | Yes | Run live with the native agent and a stand-in Git for Windows socket | Run live with Pageant, Git Bash's `ssh-agent` and 1Password |
| [`keys list`](#feature-keys-list) | Yes | Run live with no keys anywhere | Run live with keys |
| [`keys add`](#feature-keys-add) | Yes | Refusals run live | Add a real key live, at a console |
| [`keys remove`](#feature-keys-remove) | Yes | No-change cases run live | Remove real keys live |
| [`keys lock`, `keys unlock`](#feature-keys-lock-keys-unlock) | Yes | No-terminal refusals run live | Run live at a console, and confirm "doesn't support locking" |
| [`keys generate`](#feature-keys-generate) | Yes | Refusals run live | Make a real key live, at a console |
| [`keys add-new`](#feature-keys-add-new) | Yes | Refusals and help run live | Make and add a real key live, at a console |
| [`config`](#feature-config) | Yes | Unit tests for the managed block, each of `config_action`'s results, and the read, write and no-end-marker messages | Run [16. Config](docs/mdbook/src/manual-testing/16-config/README.md) |
| [`env`](#feature-env) | Yes | Unit tests for each shell's name, default and line, each output decision, telling the native pipe from other agents, and the unknown-shell message | Run [17. Env](docs/mdbook/src/manual-testing/17-env/README.md) |
| [`sudo-env`](#feature-sudo-env) | Yes: says it isn't needed | Unit tests for its line, whatever its flags, and for exiting 0 without asking about the agent | Run [18. Sudo-Env](docs/mdbook/src/manual-testing/18-sudo-env/README.md) |
| [Bridge mode](#feature-bridge-mode) | No | No | Build: the WSL relay first |
| [Continuous integration](#feature-continuous-integration) | No | No | Add a `windows-latest` job |
| [Platform README (`README_win.md`)](#feature-platform-readme-readme_winmd) | Yes | Its commands and messages checked against the code's own | Have someone new to SSH follow it on a fresh machine |

"Partly" means built, but not yet meeting its definition in [PLAN.md](PLAN.md#feature-definitions). The feature's section lists every gap.

`just confidence` passes on Windows with 220 unit tests (core 49, cli 118, platform 53), and `just check-cross` passes for Linux and macOS.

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
> `setup`, `config`, `env` and `sudo-env` exist on every platform, so `--help` is the same everywhere. Off Windows each one fails with ``{command} is not built for this operating system yet``, until the Linux and macOS plans build it.
>
> The two gaps every command had are closed:
> - An argument error exits with code 1, as every other error does. `--help` and `--version` exit with 0.
> - Errors print paths as Windows shows them, with no quotes and no doubled backslashes.
>
>> ### Feature: `status`
>>
>>> #### On Windows:
>>> the Service Control Manager reports the service's state (stopped, start pending, running, stop pending) and start type (disabled, on demand, auto). Under the default permissions only the Interactive and Service groups may read them (`LC` and `CC`); Authenticated Users may only start the service. So in a session outside those groups, such as a scheduled task's batch logon, `status` fails with ``status needs administrator rights; run it again with --elevate``, until `setup` has given the user an ACE of their own.
>>
>>> #### Gaps from the definition:
>>> 1. **Admin:** the definition says `status` needs no admin. In a session outside the Interactive and Service groups, `status` fails with the needs-admin message until `setup` has run, because the default permissions let that session read nothing about the service. No code can read the status there without that right, so closing the gap needs the definition's wording for that session first.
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
>>> 1. Close the gap: once the definition words the case of a session outside the Interactive and Service groups, make `status` follow it.
>>> 2. Run it live on a stopped agent and on a disabled one, and check the next step.
>
>> ### Feature: `start`
>>
>>> #### On Windows:
>>> the service starts on request. A disabled service can't be started. Under the default permissions, Authenticated Users may start the service, and interactive users may also read its status, which `start` reads first. So in an interactive session `start` needs no admin. A session outside the Interactive and Service groups, such as a scheduled task's batch logon, can't read the status, so `start` there fails with ``status needs administrator rights; run it again with --elevate``, until `setup` has given the user an ACE of their own.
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
>>> 5. Wait for the pipe (`wait_for_pipe` in `windows_backend.rs`). Running isn't enough: the service reports it a moment before its pipe accepts connections. So `start` opens `\\.\pipe\openssh-ssh-agent` as a client:
>>>    - Any result other than "not found" means the pipe is served. A busy pipe counts as served.
>>>    - "Not found" is retried every 100 milliseconds (`PIPE_POLL_INTERVAL`) for up to 5 seconds (`PIPE_WAIT_LIMIT`).
>>>    - A pipe that never appears gives `ServiceStalled { operation: Start }`, shown as ``the SSH agent stopped making progress while starting``.
>>> 6. On success, print ``started the SSH agent at {endpoint}``.
>>> 7. After either result line, print ``note: ssh won't find this agent yet; run `sshepherd config` `` on standard error when `ssh` won't find the agent (`ssh_finds_agent`, below). `ssh` misses a running agent just as it misses one it started, so the note follows both lines. A failure to work out where `ssh` looks prints no note, and doesn't fail `start`.
>>>
>>> `start_agent` returns the result line instead of printing it, so `env --start` can send it to standard error.
>>
>>> #### Where `ssh` looks (`ssh_finds_agent`):
>>> `IdentityAgent`, as `ssh -G` prints it, then `SSH_AUTH_SOCK`, then the fixed pipe, as [other-agent detection](#feature-other-agent-detection) works it out. `ssh` finds the agent when that's the native pipe, in either spelling: `\\.\pipe\openssh-ssh-agent` or `//./pipe/openssh-ssh-agent`. This doesn't depend on whether the agent is running, so `config` works on a stopped agent.
>>
>>> #### Verified:
>>> live, on a running agent, before the pipe wait and the note were added: "the SSH agent is already running at `\\.\pipe\openssh-ssh-agent`". Unit tests for the poll interval, for turning a missing service and a stalled start into the definition's messages, for telling the native pipe from other agents, and for the note following the already-running line (`start_report`).
>>
>>> #### Progress:
>>> 1. Run [03. Start And Stop](docs/mdbook/src/manual-testing/03-start-and-stop/README.md), including test 05, which checks the note.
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
>>> 2. Run `stop` without `--elevate` after `setup`: [15. Setup](docs/mdbook/src/manual-testing/15-setup/README.md), test 04.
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
>>> #### Implementation (built) (`crates/cli/src/commands/setup_command.rs`, `crates/platform/src/backend/windows_setup.rs`):
>>> `setup` makes three changes, in this order, which its messages name with these words for `{change}` (`setup_change_words`):
>>>
>>> | `{change}` | In place when | Made by |
>>> |---|---|---|
>>> | ``enable the SSH agent`` | the start type isn't Disabled | `WindowsBackend::enable` |
>>> | ``start the SSH agent at boot`` | the start type is Automatic | `WindowsBackend::set_autostart(true)`. "Already in place" follows the start type read before any change, so it can say `will change` while the first change is still to come |
>>> | ``let you stop the SSH agent without administrator rights`` | the allow ACEs for the user's SID in the service's DACL together grant stop, query-status and query-config rights (`WP`, `LC`, `CC`), or generic all | adding the ACE `(A;;CCLCRPWP;;;<SID>)` to the DACL. `CC`, `LC` and `RP` are in it so that stop works for the user even outside the Interactive group: `stop` reads the status first, which needs `CC` and `LC`, then stops the service, which needs `WP` and `LC` |
>>>
>>> The core crate names the changes `SetupChange` and `SetupChangeKind`. The backend lists them with `setup_changes`, and makes one with `make_setup_change`.
>>>
>>> Steps:
>>> 1. Read the start type and the service's DACL, for the user's SID (`setup_changes`).
>>> 2. Print each change: ``will change: {change}`` or ``already in place: {change}``.
>>> 3. When every change is in place, stop there, without elevating, and exit 0.
>>> 4. With `--dry-run`, print ``nothing changed, because of --dry-run`` and exit 0, whatever `--elevate` says.
>>> 5. A process that isn't elevated fails without `--elevate`, with ``setup needs administrator rights; run it again with --elevate``. With it, it relaunches through UAC, as `--elevate` does, adding the hidden `--account <SID>`, and exits with the elevated copy's code. `setup` does its own relaunch, so `main` doesn't relaunch it first.
>>> 6. The elevated copy, or a process that was already elevated, makes each change not in place, in order, and prints ``changed: {change}`` after each. The first failure stops it with ``setup stopped at {change}: {reason}``, after the lines for the changes already made.
>>>
>>> **Why the elevated copy gets the SID:** UAC can elevate a standard user as a different administrator account, so the elevated copy's own SID may not be the user's. The copy that isn't elevated reads its own SID, lists the changes for it, and passes it with `--account`. The SID is checked with `ConvertStringSidToSidW`, and the ACE is built from the SID that call returns, written back as a string, so a malformed `--account` can't inject SDDL. A user who gives `--account` themselves keeps theirs.
>>>
>>> **Why the list is printed once:** the copy that isn't elevated prints it, then relaunches. The elevated copy has the hidden `--attach-console` flag, so it prints only its `changed:` lines and any error.
>>>
>>> **Reading the DACL:** open the service with `READ_CONTROL`, which interactive users have under the default SDDL, so listing needs no admin. `QueryServiceObjectSecurity` asks for `DACL_SECURITY_INFORMATION` only, so no SACL privilege is needed, and `ConvertSecurityDescriptorToStringSecurityDescriptorW` turns it into SDDL at `SDDL_REVISION_1`.
>>>
>>> **Whether stop is allowed** (`dacl_allows_stop`):
>>> - Only the top-level `(…)` ACEs in the DACL part count. The rights of each one whose type is `A` and whose SID names the user are combined, as Windows combines them.
>>> - A SID names the user when it equals the user's SID ignoring case, or when Windows turns it into that SID. Windows writes some SIDs back as aliases, such as `LA` for the built-in Administrator account and `SY` for System, so a SID is also read with `ConvertStringSidToSidW` and written back with `ConvertSidToStringSidW` (`full_sid`) before it's compared.
>>> - Rights starting `0x` are a hex mask. Otherwise they're split into two-letter codes, of which `CC` (query config), `LC` (query status), `WP` (stop) and `GA` (generic all) count. They're never searched as a substring, so `WP` spelled across two codes, as in `SWPL`, doesn't count.
>>> - Stop is allowed when the combined rights hold `SERVICE_STOP`, `SERVICE_QUERY_STATUS` and `SERVICE_QUERY_CONFIG` (`0x25` together), because `stop` reads the status before it stops the service, or when they hold `GENERIC_ALL` (`0x10000000`). So an ACE of the user's that grants stop without query config, such as `(A;;LCRPWP;;;<SID>)`, isn't enough, and `setup` adds its own.
>>> - A descriptor with no DACL part, or a DACL marked `NO_ACCESS_CONTROL`, lets everyone stop the service, so the change counts as in place.
>>>
>>> **Adding the ACE** (`with_stop_ace`): insert it at the end of the DACL, before a top-level `S:` if there is one, otherwise at the end. A descriptor with no `D:` part gets `D:` and the ACE, in the same place. The result is converted back with `ConvertStringSecurityDescriptorToSecurityDescriptorW`, and written with `SetServiceObjectSecurity(DACL_SECURITY_INFORMATION)` on a handle opened with `WRITE_DAC`. Access denied, reading or writing, gives the needs-admin message.
>>>
>>> Every buffer Windows allocates is freed with `LocalFree` through an owned wrapper (`LocalMemory`), on every path.
>>
>>> #### Verified:
>>> unit tests for the DACL check (the default DACL, rights without stop, stop without query config, rights split across two ACEs, hex rights, `GA`, deny ACEs, a SID in another case, a SID written as an alias, and `WP` spelled across two codes), for turning an alias into its SID, for adding the ACE (last in the DACL, and before a SACL), for checking a SID, for reading the running account's SID, for which changes are in place for a disabled, a manual and an automatic service (`setup_changes_for`), for each change's words, for the `setup stopped` and needs-admin messages, for the relaunch arguments with `--account`, and for the list of changes, printed only by the copy that isn't elevated, which `--attach-console` marks.
>>
>>> #### Progress:
>>> 1. Run [15. Setup](docs/mdbook/src/manual-testing/15-setup/README.md). Its setup and teardown docs record the start type and DACL with `sc.exe`, and put them back.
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
>>> the Windows `ssh` finds the agent through the fixed pipe, so it usually needs no `IdentityAgent`. It doesn't when `SSH_AUTH_SOCK` or an `IdentityAgent` line points it somewhere else, which is exactly when `start`'s note sends the user to `sshepherd config`. So `config` follows PLAN.md's general definition, rather than always saying there's nothing to add.
>>
>>> #### Implementation (built) (`crates/cli/src/commands/config_command.rs`, `crates/core/src/ssh_config/managed_block.rs`):
>>> 1. **The file:** `config` in `%USERPROFILE%\.ssh`. A missing file reads as empty. Any other read failure gives ``failed to read {file}: {reason}``.
>>> 2. **The action** (`config_action`):
>>>    - the file's block is the current one: ``the sshepherd block in {file} is already up to date``
>>>    - the file has a different block: update it
>>>    - no block, and `ssh` finds the agent (`ssh_finds_agent`, as for `start`): ``nothing to add: ssh already finds the SSH agent``, and nothing written
>>>    - no block, and `ssh` won't find the agent: add one
>>>    - a start marker with no end marker after it: ``the sshepherd block in {file} has no end marker; remove its start marker, then run `sshepherd config` again``, and nothing written
>>> 3. **Adding or updating:** print ``{file} gets this block:``, then each line of the block, indented two spaces. With `--dry-run`, then ``nothing written, because of --dry-run``. Otherwise make `.ssh` if it's missing, write the file, and print ``added the sshepherd block to {file}`` or ``updated the sshepherd block in {file}``. A write failure gives ``failed to write {file}: {reason}``.
>>>
>>> **The block** (`ManagedBlock`) is exactly these three lines:
>>>
>>> ```text
>>> # sshepherd: start of managed block
>>> IdentityAgent //./pipe/openssh-ssh-agent
>>> # sshepherd: end of managed block
>>> ```
>>>
>>> - **Forward slashes:** `ssh_config` treats a backslash as an escape, so a backslash pipe path loses its first backslash. Forward slashes survive, and the agent answers on them. Checked on this machine with OpenSSH_for_Windows_9.5p2: `IdentityAgent \\.\pipe\openssh-ssh-agent` comes back from `ssh -G` as `\.\pipe\openssh-ssh-agent`, and `//./pipe/openssh-ssh-agent` comes back unchanged.
>>> - **At the top, with no `Host` line:** `ssh` uses the first value it finds for each setting, so a block lower down would lose to an earlier `IdentityAgent`. Lines before the first `Host` or `Match` apply to every host, so the block needs no `Host` line, and doesn't change how the user's own lines are grouped. `IdentityAgent` takes precedence over `SSH_AUTH_SOCK`, so the block fixes both causes.
>>> - **No block yet:** the block and one empty line go before the existing contents, after a byte order mark if the file starts with one.
>>> - **A block already there:** everything from the start marker to the end marker, markers included, is replaced. Its position doesn't change. A marker line counts with spaces around it.
>>> - **Line endings:** the file's own, `\r\n` when the file has any, otherwise `\n`. A new file uses `\n`.
>>> - **A new file** inherits the `.ssh` folder's permissions, which give only the user, SYSTEM and Administrators access. sshepherd doesn't change them.
>>> - **An existing file keeps its permissions.** The new contents are written to `config.sshepherd-new` beside it, which is given the file's DACL (`copy_file_access`, protected when the file's is), then renamed over it. So a write that fails part way leaves the file as it was, and a DACL the user narrowed for OpenSSH stays narrowed. The owner isn't copied, since setting another account as owner needs a privilege the user usually doesn't hold, so the file is owned by the user who ran `config`.
>>
>>> #### Verified:
>>> unit tests for the managed block (an empty file, a file without the block, replacing a different block in place, a current block unchanged, `\r\n` files, a missing end marker, finding and matching blocks), each of `config_action`'s five results, and the read, write and no-end-marker messages, with paths printed plainly. `config_in`, run on a temporary folder: a missing block is added, while `--dry-run`, nothing to add, and an up-to-date block write nothing. Writing keeps an existing file's DACL.
>>
>>> #### Progress:
>>> 1. Run [16. Config](docs/mdbook/src/manual-testing/16-config/README.md). Its setup docs put a test file in place of `~/.ssh/config`, and its teardown doc puts the user's file back.
>
>> ### Feature: `env`
>>
>>> #### On Windows:
>>> the Windows `ssh` needs no environment variable, unless `SSH_AUTH_SOCK` already names another agent. Always saying there's nothing to set would leave such a shell unfixable, which is what `env` is for. MSYS programs in Git Bash can't use the named pipe at all.
>>
>>> #### Implementation (built) (`crates/cli/src/commands/env_command.rs`, `env_shell.rs`):
>>> - **Git Bash:** when `MSYSTEM` is set and not empty. Git Bash's own `ssh` can't use the pipe, and anything exported there changes what its `ssh` uses, so `env` prints no code there. On standard error it prints ``nothing to set: ssh finds the SSH agent without SSH_AUTH_SOCK`` only when `SSH_AUTH_SOCK` is unset, empty or the native pipe, since that line would be untrue when it names another agent, then always ``note: Git Bash's own ssh can't use the Windows SSH agent``.
>>> - **Anywhere else, with `SSH_AUTH_SOCK` unset, empty or the native pipe** (`is_native_pipe`, in either spelling): ``nothing to set: ssh finds the SSH agent without SSH_AUTH_SOCK`` on standard error, and nothing on standard output.
>>> - **Otherwise:** one line on standard output that sets `SSH_AUTH_SOCK` to `\\.\pipe\openssh-ssh-agent`:
>>>
>>>   | Shell | Line |
>>>   |---|---|
>>>   | `powershell` | `$env:SSH_AUTH_SOCK = '\\.\pipe\openssh-ssh-agent'` |
>>>   | `bash`, `zsh` | `export SSH_AUTH_SOCK='\\.\pipe\openssh-ssh-agent'` |
>>>   | `fish` | `set -gx SSH_AUTH_SOCK '\\\\.\\pipe\\openssh-ssh-agent'` (fish reads `\\` inside single quotes as one backslash) |
>>>
>>>   A `'` in the value is written as `''` for PowerShell, `'\''` for bash and zsh, and `\'` for fish.
>>> - **The shell:** `--shell` names it, matched exactly: `bash`, `zsh`, `fish` or `powershell`. Without it, `bash` in Git Bash and `powershell` elsewhere. Any other name gives ``unknown shell {name}; give --shell bash, zsh, fish or powershell``. `--shell` is a plain string rather than a clap value list, so the message is sshepherd's own.
>>> - **`--start`:** starts the agent first, as `start` does, with every line `start` prints, its note included, sent to standard error.
>>> - **The order:** the shell is checked first, then `--start` runs, then the output is printed, so nothing reaches standard output unless every step passed.
>>
>>> #### Verified:
>>> unit tests for each shell's name, its default with and without `MSYSTEM` (an empty one counts as unset), names that are refused, each shell's line and its quoting, each of `env_output`'s decisions, telling the native pipe from other agents, and the unknown-shell message. `env_report`: an unknown shell is refused before `--start` asks about the agent, a start that fails gives an error and nothing to print, and what `--start` says goes with the messages, not the code.
>>
>>> #### Progress:
>>> 1. Run [17. Env](docs/mdbook/src/manual-testing/17-env/README.md). Its last test needs Git for Windows.
>
>> ### Feature: `sudo-env`
>>
>>> #### On Windows:
>>> not needed. An elevated process runs as the same user SID and reaches the same agent through the fixed pipe. `runas /user:Other` runs as a different SID with its own key store, and that's correct.
>>
>>> #### Implementation (built):
>>> whatever its flags, `--install` and `--dry-run` included, it prints ``sudo-env isn't needed here: an elevated process uses the same SSH agent`` on standard output, changes nothing, and exits 0.
>>
>>> #### Progress:
>>> 1. Run [18. Sudo-Env](docs/mdbook/src/manual-testing/18-sudo-env/README.md).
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
>>> #### Written ([README_win.md](README_win.md)):
>>> It covers what the [Platform READMEs definition](PLAN.md#feature-platform-readmes) lists, for Windows:
>>> - installing the OpenSSH Client feature
>>> - `enable --elevate`, `start` and `setup --elevate`
>>> - making and adding a key, with `keys add-new`
>>> - that the Windows `ssh` finds the agent with no setup, and `config` and `env` for when `SSH_AUTH_SOCK` or `IdentityAgent` points elsewhere
>>> - why Git Bash's `ssh-add` can't see the agent, and to use `C:\Windows\System32\OpenSSH\ssh-add.exe`
>>> - that WSL can't reach the agent until bridge mode exists
>>>
>>> It's the first README to be written. Its commands and messages were checked against the code's own.
>>
>>> #### Progress:
>>> 1. Have someone new to SSH follow it on a machine where the agent is still disabled.

## Order of work on Windows

This follows the milestones in [PLAN.md's order of work](PLAN.md#order-of-work).

Milestone 2, the Windows agent:

1. Close every gap from the definitions that the feature sections list, including the two every command shares. Done.
2. Run every built command live at a console, with a throwaway key: the admin commands with `--elevate`, then add, list, remove, lock, unlock, generate and add-new. Record the results in the progress overview.
3. Build `setup`. Built; it still needs running live, through [15. Setup](docs/mdbook/src/manual-testing/15-setup/README.md).
4. Build other-agent detection, and list other agents in `status`. Built, which closed `status`'s gap in listing other agents. It still needs running live with each other agent installed.
5. Write `README_win.md`. Done.

Then, after milestone 3 (macOS and Linux):

6. Build `config` and `env` (milestone 4). Built on Windows ahead of milestone 3, with `sudo-env`, and with the manual tests [16. Config](docs/mdbook/src/manual-testing/16-config/README.md), [17. Env](docs/mdbook/src/manual-testing/17-env/README.md) and [18. Sudo-Env](docs/mdbook/src/manual-testing/18-sudo-env/README.md) to run.
7. CI on `windows-latest` (milestone 6).
8. Bridge mode (milestone 7).
