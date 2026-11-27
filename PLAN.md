# sshepherd: summary plan

sshepherd is a Rust library and CLI that detects, starts, stops, configures and manages the SSH agent on Windows, Linux and macOS. It installs with `cargo install sshepherd`.

This summary holds what every platform shares:
- the goal and the design
- the [feature definitions](#feature-definitions), which say what each feature must do on every OS, whatever the code does today
- the shared code and the decisions
- every feature's state on each OS
- the order of work

Each OS has its own implementation plan, saying how every feature is built on that OS:

- [PLAN_win.md](PLAN_win.md): Windows
- [PLAN_linux.md](PLAN_linux.md): Linux
- [PLAN_macos.md](PLAN_macos.md): macOS

Every change keeps the summary and the affected OS plans true.

## Goal and audience

sshepherd is for people who are new to SSH. The native agent is hard to find and start on every OS, and it's off by default on Windows. sshepherd makes getting an agent running and keys into it one command each.

- **Every error names the next command to run.** For example: "the SSH agent is disabled; run `sshepherd enable --elevate` first".
- **Nothing hard to undo happens without the user asking for it.**

## Design

**Design A, now: manage each platform's own agent.** sshepherd finds the agent, starts and stops it, enables it, sets it to start automatically, and adds, lists, removes and locks its keys. It never holds a private key. Making and adding keys go through the platform's own `ssh-keygen` and `ssh-add`.

**Design B, later and optional: a bridge.** Our own agent, or a relay, serving the Windows named pipe, Git for Windows' MSYS socket and WSL from one process. That would mean security-sensitive code: zeroized memory, `mlock`, confirmation prompts, and access control on the socket or pipe. It matters mainly on Windows.

Rules every command follows on every OS:

- **Per-user by default.** Only the commands that need admin rights ask for them, and only when they're run.
- **Errors name the next step.**
- **Check before acting.** Key commands confirm the agent is running before they do anything.
- **Never write over a file.** Never touch key files when removing keys from the agent.
- **Never handle a password or private key.** UAC, sudo, `ssh-keygen` and `ssh-add` ask for those. The one exception is the passphrase for `keys lock`/`unlock`: it's part of the agent protocol, so sshepherd reads it from the terminal without showing it and wipes it from memory after use.
- **Show the platform's real behaviour, don't hide it.** Keys survive a restart on Windows but not on Linux, and `stop` says which.

> ## Feature definitions
>
> These say what each feature must do for the user. They're the requirement: the code is checked against them, and every difference is work in the OS plans. Where the OSes genuinely differ, the definition says what must hold everywhere, and the OS plan says how.
>
>> ### Rules for every feature
>>
>> - **"The agent"** is the agent sshepherd manages on this OS. Each OS plan names it.
>> - **`<key>`** names a key in one of three ways:
>>   - its private key file
>>   - its `.pub` file
>>   - its fingerprint, as `keys list` prints it
>> - **Check before acting.** A feature that talks to the agent first checks that the agent is usable. If it isn't, the feature stops before doing anything, with an error naming the fix:
>>   - not installed: how to install it on this OS
>>   - disabled: `sshepherd enable`
>>   - not running: `sshepherd start`
>> - **Say what happened.** A feature that changes something prints one line saying what changed. A feature that finds nothing to change says so, for example "the SSH agent is already running", and succeeds.
>> - **Errors** are one line. They say what went wrong and the next command or step that fixes it.
>> - **Exit codes:** 0 when the requested result holds, including when nothing needed changing. 1 on any error.
>> - **Nothing hard to undo without asking.** Removing every key needs `--all`. No file is ever written over. Every feature that changes system settings or config files shows the change first, offers `--dry-run`, and can be undone.
>> - **Admin only where the OS demands it.** A feature that needs admin and doesn't have it fails with an error naming `--elevate`. Nothing elevates unless `--elevate` is given.
>> - **Passwords and private keys stay with the OS's own tools.** sshepherd never asks for, reads or stores a private key or its passphrase. The one exception is the lock passphrase, which the agent protocol requires sshepherd to send. It's read without being shown, and wiped from memory after use.
>> - **A prompt needs a terminal.** A feature that must ask the user something fails at once, with an error saying a terminal is needed, when there's no terminal. It never waits forever.
>
>> ### Feature: `status`
>>
>>> #### Purpose:
>>> tell the user in one look whether they have a working agent, and what to do next.
>>
>>> #### Usage:
>>> ```shell 
>>> sshepherd status
>>> ```
>>
>>> #### Admin:
>>> - Not required
>>
>>> #### Shows:
>>> - **The agent:** whether it's installed, its state (stopped, starting, stopping or running), its startup setting (disabled, manual or automatic), and its endpoint.
>>> - **Every other agent found** (see [other-agent detection](#feature-other-agent-detection)).
>>> - **Which agent `ssh` will actually use,** and a warning when that isn't the agent sshepherd manages.
>>> - **The next step** when the agent isn't usable, for example "run `sshepherd start`".
>>
>>> #### Exit:
>>> - 0 whenever the status could be read, even if the agent is stopped or missing.
>
>> ### Feature: `start`
>>
>>> #### Purpose:
>>> get the agent running.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd start
>>> ```
>>
>>> #### Admin:
>>> - Only where the OS requires it
>>
>>> #### Behaviour:
>>> 1. If the agent is already running, say so with its endpoint, and succeed.
>>> 2. Otherwise start it, and wait until it accepts connections. An agent that doesn't come up gives an error saying it stalled.
>>> 3. Print that it started, and its endpoint.
>>> 4. If `ssh` won't find this agent, say how to fix that: `sshepherd config`.
>>
>>> #### Refuses:
>>> - a missing agent, saying how to install it
>>> - a disabled agent, naming `sshepherd enable`
>>
>>> #### Exit:
>>> - 0 when the agent is running at the end, including when it already was.
>>> - 1 when it isn't: the agent is missing or disabled, admin rights are refused, or it stalled while starting.
>
>> ### Feature: `stop`
>>
>>> #### Purpose:
>>> stop the agent.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd stop
>>> ```
>>
>>> #### Admin:
>>> - Only where the OS requires it. `setup` removes that need where it can
>>
>>> #### Behaviour:
>>> - If it's already stopped, say so and succeed.
>>> - Otherwise stop it, and wait until it has stopped.
>>> - Print that it stopped, and what happened to its keys on this OS:
>>>   - kept, and back on the next start
>>>   - discarded
>>>   - discarded, but restorable from the OS keychain
>>
>>> #### Exit:
>>> - 0 when the agent is stopped at the end, including when it already was.
>>> - 1 when it isn't: admin rights are refused, or it stalled while stopping.
>
>> ### Feature: `enable`
>>
>>> #### Purpose:
>>> allow the agent to start.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd enable
>>> ```
>>
>>> #### Admin:
>>> - Only where the OS requires it
>>
>>> #### Behaviour:
>>> - It changes only whether the agent may start. It doesn't start the agent, and doesn't change autostart.
>>> - If the agent is already enabled, say so and succeed.
>>> - Otherwise print that it's enabled, and that `sshepherd start` starts it.
>>
>>> #### Exit:
>>> - 0 when the agent may start at the end, including when it already could.
>>> - 1 when it can't: the agent is missing, or admin rights are refused.
>
>> ### Feature: `disable`
>>
>>> #### Purpose:
>>> stop the agent from starting at all.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd disable
>>> ```
>>
>>> #### Admin:
>>> - Only where the OS requires it
>>
>>> #### Behaviour:
>>> - It changes only whether the agent may start.
>>> - A running agent keeps running. The output says so, and that `sshepherd stop` stops it.
>>> - If the agent is already disabled, say so and succeed.
>>
>>> #### Never:
>>> - discards keys
>>
>>> #### Exit:
>>> - 0 when the agent can't start at the end, including when it already couldn't, and even if it's still running.
>>> - 1 when it still can: the agent is missing, or admin rights are refused.
>
>> ### Feature: `autostart`
>>
>>> #### Purpose:
>>> choose whether the agent starts by itself, at login or at boot, or only when asked.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd autostart on
>>> sshepherd autostart off
>>> ```
>>
>>> #### Admin:
>>> - Only where the OS requires it
>>
>>> #### Behaviour:
>>> - Set the choice and print it. If it's already set that way, say so and succeed.
>>> - Where the OS has no separate "start by itself" setting, explain what the agent does instead, and which feature controls it. For example, an agent that always starts on first use is controlled by `enable` and `disable`.
>>
>>> #### Refuses:
>>> - a disabled agent, naming `sshepherd enable`
>>
>>> #### Exit:
>>> - 0 when the agent will, or won't, start by itself as asked, including when that was already so.
>>> - 1 when the choice can't be made: the agent is disabled, admin rights are refused, or the OS has no setting for the choice asked.
>
>> ### Feature: `--elevate`
>>
>>> #### Purpose:
>>> run one command with admin rights, without the user having to open an admin terminal.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd <command> --elevate
>>> ```
>>
>>> #### Admin:
>>> - Asks for it, through the OS's own prompt
>>
>>> #### Behaviour:
>>> 1. If sshepherd already has admin rights, run the command as it is.
>>> 2. Otherwise ask for admin rights through the OS's own prompt (UAC, sudo or polkit), and run the same command with them.
>>> 3. Its output appears in the same terminal, and its exit code becomes sshepherd's.
>>
>>> #### Refuses:
>>> - a declined prompt, with an error saying so
>>
>>> #### Never:
>>> - reads, asks for or stores a password
>>> - elevates without the flag
>>
>>> #### Exit:
>>> - The elevated command's own exit code.
>>> - 1 when the command couldn't be run with admin rights: the prompt was declined, or elevation failed.
>
>> ### Feature: `setup`
>>
>>> #### Purpose:
>>> do, once and with one admin prompt, everything that would otherwise need admin rights again and again, so day-to-day commands never need `--elevate`.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd setup --elevate
>>> sshepherd setup --dry-run
>>> sshepherd setup --undo --elevate
>>> ```
>>
>>> #### Admin:
>>> - Required, given with `--elevate`. `--dry-run` doesn't need it
>>
>>> #### Behaviour:
>>> 1. List every change it will make, and make them.
>>> 2. Each change is skipped if it's already in place, so running `setup` twice changes nothing the second time.
>>> 3. `--dry-run` lists the changes and makes none.
>>> 4. `--undo` reverses every change `setup` makes.
>>>
>>> What it changes is OS-specific, and each OS plan lists it.
>>
>>> #### Exit:
>>> - 0 when every change is in place at the end, including changes already in place.
>>> - With `--undo`: 0 when every change is reversed.
>>> - With `--dry-run`: 0 when the list was shown.
>>> - 1 when any change fails. The error says which changes were made and which weren't.
>
>> ### Feature: Other-agent detection
>>
>>> #### Purpose:
>>> find every SSH agent present for the user, so a newcomer understands why `ssh` uses the agent it does.
>>
>>> #### Usage:
>>> Shown by `status`:
>>> ```shell
>>> sshepherd status
>>> ```
>>
>>> #### Admin:
>>> - Not required
>>
>>> #### Behaviour:
>>> - **Find each agent:** the one sshepherd manages, desktop keyrings, password managers, gpg-agent, Pageant, Git for Windows' agent, and any other agent socket or pipe.
>>> - **For each, report:** its kind, its endpoint, whether it answers, and whether it's the one `ssh` will use.
>>> - **Conflicts:** when `ssh` uses an agent other than the one sshepherd manages, `status` shows the conflict with its fix.
>>
>>> #### Never:
>>> - changes, stops or takes over another agent
>>
>>> #### Exit:
>>> - As `status`: 0 whenever the status could be read. Finding other agents, or a conflict, doesn't change it.
>
>> ### Feature: `keys list`
>>
>>> #### Purpose:
>>> show all the user's keys in one place: the key files on disk, and the keys the agent holds.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd keys list
>>> ```
>>
>>> #### Admin:
>>> - Not required
>>
>>> #### Shows:
>>> One table, with key files and agent keys matched by fingerprint. Each row says:
>>> - whether the agent holds the key
>>> - its fingerprint, comment and type
>>> - its file
>>>
>>> A key the agent holds with no matching file is marked as such.
>>
>>> #### Behaviour:
>>> - **Agent not running:** the files are still listed, with a note saying how to start it.
>>> - **Agent may be locked:** the list says so.
>>> - **Problems,** such as an unreadable `.pub` or an unknown home folder, are listed after the table and never stop it.
>>> - **Nothing found:** it says so, and where it looked.
>>
>>> #### Exit:
>>> - 0 whenever the list could be shown, including when the agent isn't running, nothing was found, or some files couldn't be read.
>>> - 1 when the key folder exists but can't be listed, or a running agent can't be asked for its keys.
>
>> ### Feature: `keys add`
>>
>>> #### Purpose:
>>> put a key into the agent, so `ssh` can use it.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd keys add [<key>] [--lifetime <time>] [--confirm]
>>> ```
>>
>>> #### Admin:
>>> - Not required
>>
>>> #### Behaviour:
>>> 1. Check that the agent is usable.
>>> 2. Find the private key from `<key>`. With no `<key>`, add the standard key files in `~/.ssh` that exist (`id_ed25519`, `id_ecdsa`, `id_rsa`).
>>> 3. If the agent already holds the key, say so and stop, so nobody types a passphrase for nothing.
>>> 4. Otherwise hand the key to the OS's own `ssh-add`, which asks for the passphrase. The key goes to the agent sshepherd checked, whatever the environment says.
>>> 5. Print that it was added, as `keys list` shows it, and how long the agent keeps it on this OS.
>>
>>> #### Options:
>>> - **`--lifetime <time>`:** the agent forgets the key after that long.
>>> - **`--confirm`:** the agent asks the user before each use.
>>
>>> #### Refuses:
>>> - no private key at the path given, naming `keys list`
>>> - a fingerprint no key file has, saying to give the path instead
>>>
>>> A wrong passphrase shows the OS tool's own message, with how to try again.
>>
>>> #### Exit:
>>> - 0 when every key asked for is in the agent at the end, including keys it already held.
>>> - 1 when any isn't: the agent isn't usable, a key can't be found, no standard key file exists when none was named, or `ssh-add` failed.
>
>> ### Feature: `keys remove`
>>
>>> #### Purpose:
>>> take a key out of the agent. The key files stay.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd keys remove <key>
>>> sshepherd keys remove --all
>>> ```
>>
>>> #### Admin:
>>> - Not required
>>
>>> #### Behaviour:
>>> 1. Check that the agent is usable.
>>> 2. **One key:** if the agent doesn't hold it, give an error naming `keys list`. Otherwise remove it, and print "removed" with the key.
>>> 3. **`--all`:** remove every key, and say so. Leaving out the key never removes everything, and `--all` can't be combined with a key.
>>> 4. Where the agent stores keys across restarts, the output says the removal is permanent too.
>>
>>> #### Never:
>>> - touches key files
>>
>>> #### Exit:
>>> - One key: 0 when it was removed. 1 when the agent isn't usable, or doesn't hold it.
>>> - `--all`: 0 when the agent holds no keys at the end, including when it held none. 1 when the agent isn't usable.
>
>> ### Feature: `keys lock`
>>
>>> #### Purpose:
>>> make the agent refuse to use or list its keys until it's unlocked, for example when stepping away, without removing them.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd keys lock
>>> ```
>>
>>> #### Admin:
>>> - Not required
>>
>>> #### Behaviour:
>>> 1. Check that the agent is usable.
>>> 2. Ask for a new passphrase twice, without showing it.
>>> 3. Refuse an empty passphrase, or two that differ. In either case the agent stays unlocked.
>>> 4. Lock the agent, and say that `sshepherd keys unlock` unlocks it.
>>> 5. Wipe the passphrase from memory.
>>
>>> #### Refuses:
>>> - an agent that's already locked, saying so
>>> - an agent that can't be locked, saying so plainly
>>
>>> #### Exit:
>>> - 0 when the agent was locked.
>>> - 1 when it wasn't:
>>>   - the agent isn't usable, or is already locked
>>>   - it can't be locked
>>>   - the passphrases were empty or differed
>>>   - there's no terminal
>
>> ### Feature: `keys unlock`
>>
>>> #### Purpose:
>>> let a locked agent use its keys again.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd keys unlock
>>> ```
>>
>>> #### Admin:
>>> - Not required
>>
>>> #### Behaviour:
>>> 1. Check that the agent is usable.
>>> 2. Ask once for the passphrase, without showing it.
>>> 3. Unlock the agent, and say so.
>>> 4. Wipe the passphrase from memory.
>>
>>> #### Refuses:
>>> - a wrong passphrase, saying so and that the user can try again
>>> - an agent that isn't locked, saying so
>>
>>> #### Exit:
>>> - 0 when the agent was unlocked.
>>> - 1 when it wasn't:
>>>   - the agent isn't usable, or isn't locked
>>>   - the passphrase was wrong
>>>   - there's no terminal
>
>> ### Feature: `keys generate`
>>
>>> #### Purpose:
>>> make a new key pair that's ready to use, with no SSH knowledge needed.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd keys generate [<name>] [--type ed25519|rsa|ecdsa] [--comment <text>]
>>> ```
>>
>>> #### Admin:
>>> - Not required
>>
>>> #### Behaviour:
>>> - **Where the key goes:**
>>>   - A plain name, such as `github`, goes in `~/.ssh`.
>>>   - A path is used as given.
>>>   - With no name, the key gets the usual name for its type, such as `id_ed25519`.
>>> - **Type:** Ed25519 unless `--type` says otherwise. The help says when to pick another.
>>> - **Comment:** the label stored with the key. Without one, the OS tool's default, the user and computer name.
>>> - **Passphrase:** asked for by the OS's own `ssh-keygen`.
>>> - **Files:** `~/.ssh` is created if it's missing. Both it and the private key get the permissions `ssh` requires on this OS.
>>> - **Output:** the new key's fingerprint, both file paths, which one to keep secret and which to give to servers and sites such as GitHub, and the next step: `sshepherd keys add <path>`.
>>> - **The agent:** not needed. It doesn't have to be running.
>>
>>> #### Refuses:
>>> - a name ending in `.pub`, saying to give the private key's name
>>> - any name whose private key or `.pub` already exists, saying to pick another name
>>
>>> #### Never:
>>> - writes over a file
>>> - adds the key to the agent
>>
>>> #### Exit:
>>> - 0 when both files of the new key exist.
>>> - 1 when they don't: the name was refused, `.ssh` couldn't be made, or `ssh-keygen` failed or was cancelled.
>
>> ### Feature: `keys add-new`
>>
>>> #### Purpose:
>>> make a new key and put it in the agent, in one step.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd keys add-new [<name>] [--type …] [--comment <text>] [--lifetime <time>] [--confirm]
>>> ```
>>
>>> #### Admin:
>>> - Not required
>>
>>> #### Behaviour:
>>> 1. Check that the agent is usable, before anything is made.
>>> 2. Make the key exactly as `keys generate` does. The arguments are the same.
>>> 3. Add it exactly as `keys add` does. The options are the same.
>>> 4. The passphrase is typed twice: once to protect the new key, and once to add it. The help says why: sshepherd never holds the passphrase itself.
>>> 5. If adding fails, the key stays on disk, and the error gives the `sshepherd keys add <path>` command that adds it.
>>
>>> #### Exit:
>>> - 0 when the new key exists and is in the agent.
>>> - 1 when either isn't so, including when the key was made but not added. The error then gives the `sshepherd keys add <path>` command.
>
>> ### Feature: Keychain support
>>
>>> #### Purpose:
>>> on an OS with a login keychain, such as macOS, let a key's passphrase be stored there, so the key can go back into the agent without typing it.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd keys add <key> --keychain
>>> sshepherd keys add-new [<name>] --keychain
>>> sshepherd keys add --keychain-load
>>> sshepherd config --keychain
>>> ```
>>
>>> #### Admin:
>>> - Not required
>>
>>> #### Behaviour:
>>> - **Store:** `keys add` and `keys add-new` take `--keychain`, which stores the passphrase while adding the key.
>>> - **Restore:** `keys add --keychain-load` adds every key whose passphrase is stored, for example after a restart.
>>> - **Use automatically:** `config --keychain` makes `ssh` add keys to the agent by itself, using the stored passphrase.
>>>
>>> On an OS without a keychain the options don't exist, and the help doesn't show them.
>>
>>> #### Exit:
>>> - The `--keychain` options exit as the command they're given to: `keys add`, `keys add-new` or `config`.
>>> - `keys add --keychain-load`: 0 when every key with a stored passphrase is in the agent at the end. 1 when any isn't.
>
>> ### Feature: `config`
>>
>>> #### Purpose:
>>> make every `ssh` on the machine use the agent sshepherd manages, whatever shell or program starts it. On Windows, also make Git use the Windows `ssh`.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd config [--dry-run] [--remove]
>>> ```
>>
>>> #### Admin:
>>> - Not required
>>
>>> #### Behaviour:
>>> - **The change:** a managed block between marker comments in `~/.ssh/config`. The rest of the file is never changed.
>>> - **A new file** gets the permissions `ssh` requires.
>>> - **Before writing,** show the change. `--dry-run` shows it and writes nothing.
>>> - **Running it again** changes nothing.
>>> - **`--remove`** takes the block out.
>>
>>> #### Exit:
>>> - 0 when the managed block is in place at the end, including when it already was.
>>> - With `--remove`: 0 when the block is gone at the end, including when there was none.
>>> - With `--dry-run`: 0 when the change was shown.
>>> - 1 when the file couldn't be read or written.
>
>> ### Feature: `env`
>>
>>> #### Purpose:
>>> point the current shell at the agent, for programs that read `SSH_AUTH_SOCK` rather than `~/.ssh/config`.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd env [--shell bash|zsh|fish|powershell] [--start]
>>> eval "$(sshepherd env)"
>>> ```
>>>
>>> Each shell has its own equivalent of the `eval` line.
>>
>>> #### Admin:
>>> - Not required
>>
>>> #### Behaviour:
>>> - **Output:** shell code on standard output, and explanations only on standard error, so `eval` gets only code.
>>> - **Shell:** the current one, unless `--shell` names another.
>>> - **`--start`:** starts the agent first if it isn't running.
>>> - **Where no variable is needed,** say so on standard error, and print nothing to evaluate.
>>
>>> #### Exit:
>>> - 0 when it printed code to evaluate, or said none is needed.
>>> - 1 when it couldn't: the shell is unknown, or `--start` couldn't start the agent.
>>>
>>> Nothing is printed to standard output on an error, so `eval` runs nothing.
>
>> ### Feature: `sudo-env`
>>
>>> #### Purpose:
>>> let commands run with `sudo`, such as `sudo git pull`, use the user's agent.
>>
>>> #### Usage:
>>> ```shell
>>> sshepherd sudo-env
>>> sshepherd sudo-env --install --elevate
>>> ```
>>
>>> #### Admin:
>>> - Required for `--install`, given with `--elevate`
>>
>>> #### Behaviour:
>>> - **By default:** print two forms. One keeps the agent for a single command. The other is the permanent rule.
>>> - **`--install`:** install the permanent rule. It's validated first, so a broken rule can never be installed and lock the user out of sudo.
>>> - **Where it isn't needed,** such as on Windows, say so.
>>
>>> #### Never:
>>> - loosens the agent's permissions
>>> - lets another user account reach the agent
>>
>>> #### Exit:
>>> - 0 when the forms were printed.
>>> - With `--install`: 0 when the rule is installed at the end, including when it already was.
>>> - 1 when the rule failed validation, admin rights were refused, or it couldn't be installed. A rule that fails validation is never installed.
>
>> ### Feature: Bridge mode
>>
>>> #### Purpose:
>>> let SSH clients that can't reach the native agent use it anyway, so one agent serves everything on the machine.
>>
>>> #### Admin:
>>> - Not required
>>
>>> #### Behaviour:
>>> - **Opt-in and per-user,** started and stopped like the agent.
>>> - **What it relays:** agent messages between those clients and the native agent.
>>> - **Which clients** depend on the OS. On Windows, they're WSL, Git for Windows' `ssh` and Pageant clients. Where every client can already reach the agent, bridge mode isn't offered.
>>
>>> #### Never:
>>> - holds or reads keys
>>
>>> #### Exit:
>>> - Defined with its commands, which aren't defined yet. They follow the same rule as `start` and `stop`: 0 when the bridge is in the state asked for, including when it already was, and 1 otherwise.
>
>> ### Feature: Continuous integration
>>
>>> #### Purpose:
>>> prove every change works on all three OSes before it's merged.
>>
>>> #### Behaviour:
>>> - **Every change:** build, lint and test on Windows, Linux and macOS runners.
>>> - **Live key checks:** where a runner can host a real agent, run the key features against it.
>>> - **Releases:** build a binary for each platform.
>>
>>> #### Exit:
>>> - Not a command, so it has no exit code. A run passes only when every job, on every OS, passes.
>
>> ### Feature: Platform READMEs
>>
>>> #### Purpose:
>>> take a newcomer on each OS from nothing to a working key in the agent, using sshepherd.
>>
>>> #### Behaviour:
>>> - **One README per OS,** written for someone who has never used SSH. It covers installing what's needed, getting the agent running, making and adding a key, making `ssh` and Git use it, and that OS's pitfalls.
>>> - **A short `README.md`** says what sshepherd is, and sends each reader to their OS's README.
>>
>>> #### Exit:
>>> - Not a command, so they have no exit code.

## How the platforms differ

| | Windows | Linux | macOS |
|---|---|---|---|
| **The agent sshepherd manages** | The `ssh-agent` service | sshepherd's own `ssh-agent`: a systemd user unit, or a spawned process | Apple's launchd agent `com.openssh.ssh-agent` |
| **Endpoint** | `\\.\pipe\openssh-ssh-agent` | `$XDG_RUNTIME_DIR/sshepherd/agent.sock` | The socket in `launchctl getenv SSH_AUTH_SOCK` |
| **Admin needed for** | `stop` (until `setup`), `enable`, `disable`, `autostart` | Only system files: sudoers, `/etc/ssh` | Only system files: sudoers, `/etc/ssh` |
| **Elevation** | UAC, through `--elevate` | sudo or pkexec, through `--elevate` | sudo, through `--elevate` |
| **Keys after `stop`** | Kept, in the registry | Discarded | Discarded; Keychain can restore them |
| **`ssh-keygen`, `ssh-add`** | `%SystemRoot%\System32\OpenSSH`, by full path | On the `PATH` | `/usr/bin`, by full path |
| **How `ssh` finds the agent** | The fixed pipe | `SSH_AUTH_SOCK`, or `IdentityAgent` (`config`) | `SSH_AUTH_SOCK` set by launchd, or `IdentityAgent` |
| **Main competing agents** | 1Password, Bitwarden, Pageant, Git for Windows' MSYS agent | gnome-keyring/gcr, gpg-agent, 1Password, Bitwarden | 1Password, Secretive, gpg-agent |

## Every feature on every OS

| Feature | Windows | Linux | macOS |
|---|---|---|---|
| [`status`](#feature-status) | Partly built, run live | Planned | Planned |
| [`start`](#feature-start) | Partly built, run live | Planned | Planned |
| [`stop`](#feature-stop) | Partly built, not run live | Planned | Planned |
| [`enable`](#feature-enable), [`disable`](#feature-disable) | Partly built, not run live | Planned (systemd mode) | Planned |
| [`autostart`](#feature-autostart) | Partly built, not run live | Planned (systemd mode) | Planned; always on demand |
| [`--elevate`](#feature---elevate) | Built, not run live | Planned (sudo) | Planned (sudo) |
| [`setup`](#feature-setup) | Planned (service permissions) | Planned (sudoers, system config) | Planned (sudoers, system config) |
| [Other-agent detection](#feature-other-agent-detection) | Planned | Planned | Planned |
| [`keys list`](#feature-keys-list) | Partly built, run live with no keys | Shared code, never compiled | Shared code, never compiled |
| [`keys add`](#feature-keys-add) | Partly built, refusals run live | Shared code, never compiled | Shared code, never compiled |
| [`keys remove`](#feature-keys-remove) | Partly built, no-change cases run live | Shared code, never compiled | Shared code, never compiled |
| [`keys lock`](#feature-keys-lock), [`keys unlock`](#feature-keys-unlock) | Partly built, not run live | Shared code, never compiled | Shared code, never compiled |
| [`keys generate`](#feature-keys-generate) | Partly built, refusals run live | Shared code, never compiled | Shared code, never compiled |
| [`keys add-new`](#feature-keys-add-new) | Partly built, refusals run live | Shared code, never compiled | Shared code, never compiled |
| [Keychain support](#feature-keychain-support) | Not applicable | Not applicable | Planned |
| [`config`](#feature-config) | Planned (Git `core.sshCommand` fix) | Planned (`IdentityAgent`) | Planned (`IdentityAgent`, `UseKeychain`) |
| [`env`](#feature-env) | Planned | Planned | Planned |
| [`sudo-env`](#feature-sudo-env) | Not needed | Planned | Planned |
| [Bridge mode](#feature-bridge-mode) | Planned (WSL, MSYS, Pageant) | Not needed | Not needed |
| [Continuous integration](#feature-continuous-integration) | Planned (`windows-latest`) | Planned (`ubuntu-latest`) | Planned (`macos-latest`) |
| [Platform READMEs](#feature-platform-readmes) | Planned (`README_win.md`, first) | Planned (`README_linux.md`) | Planned (`README_macos.md`) |

"Built" means it passes `just confidence` on Windows, with 93 unit tests (core 37, cli 40, platform 16), and meets its definition. "Partly built" means built, but not yet meeting its definition; [PLAN_win.md](PLAN_win.md) lists every gap. Every command also has one shared gap: an argument error exits with code 2, clap's default, where the definitions say 1. "Run live" means run against the real agent on the development machine. That machine's agent was running and empty, with no key files in `~/.ssh`. No real key has been added, removed, locked, unlocked or generated yet.

## Shared architecture

### Crates

| Crate | Package | Holds |
|---|---|---|
| `crates/core` | `sshepherd-core` | The `AgentBackend` trait and the types it reports; the agent protocol client; key data: fingerprints, `.pub` files, the `~/.ssh` scan, key types |
| `crates/platform` | `sshepherd-platform` | One backend per OS behind `cfg` gates, with `NativeBackend` naming the one for the target being built; the system's OpenSSH programs (`SshKeygen`, `SshAdd`, `SystemProgram`) |
| `crates/cli` | `sshepherd` | The binary: argument parsing, commands, elevation, and errors that name the next step. The package is named `sshepherd` so that `cargo install sshepherd` installs it |

All three are MIT-licensed. Version, edition, licence and repository come from `[workspace.package]`.

### The backend trait

Each OS implements this. Everything above it is shared.

```rust
pub trait AgentBackend {
    type Error: StdError;

    fn detect(&self) -> Vec<DetectedAgent>;            // every agent present
    fn status(&self) -> Result<AgentStatus, Self::Error>;
    fn start(&self) -> Result<Endpoint, Self::Error>;   // socket path or pipe name
    fn stop(&self) -> Result<(), Self::Error>;
    fn enable(&self) -> Result<(), Self::Error>;        // a disabled agent can't start at all
    fn disable(&self) -> Result<(), Self::Error>;
    fn set_autostart(&self, enabled: bool) -> Result<(), Self::Error>;
}
```

- `AgentStatus` is `NotInstalled`, or `Installed { state, startup }`. It shows as, for example, "running (automatic) at …", "stopped (disabled)" or "not installed".
- `AgentState` is `Stopped`, `Starting`, `Stopping` or `Running(Endpoint)`.
- `StartupType` is `Disabled`, `Manual` or `Automatic`.
- `Endpoint` is `UnixSocket(path)` or `NamedPipe(path)`. `Endpoint::path` gives the value `SSH_AUTH_SOCK` takes.
- `DetectedAgent` carries an `AgentKind`: `Native`, `GnomeKeyring`, `GpgAgent`, `OnePassword`, `Bitwarden` or `Pageant`. The macOS plan adds `Secretive`.
- `Operation` names each backend operation in errors.

### Agent protocol client

`AgentClient` (`crates/core/src/protocol/agent_client.rs`) speaks the SSH agent protocol from the IETF draft draft-miller-ssh-agent, which OpenSSH implements. It's the same code on every OS, over a named pipe on Windows and a Unix socket elsewhere (`AgentStream`).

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

- **Reply limit:** a reply over 256 KiB is refused. That's OpenSSH's own `AGENT_MAX_LEN`.
- **Malformed replies:** a reply that ends early, or a key count larger than the keys sent, gives `ReplyTruncated`. An unexpected message type gives `ReplyUnexpected`.

### Key data

- **Fingerprints (`KeyFingerprint`):** `SHA256:` followed by the unpadded base64 of the SHA-256 of the public key blob, as OpenSSH prints them. Parsing one checks the prefix, the base64 and the hash length.
- **`.pub` files (`PublicKeyFile`):** one line holding the key type, the base64 key data, and an optional comment, which may contain spaces.
  - `path_for` maps either file of a pair to its `.pub`.
  - `private_key_path_for` maps either file to the private key.
- **The `~/.ssh` scan (`KeyFileScan`):** reads every `.pub` in the folder. A missing folder gives an empty scan. A `.pub` that can't be read or parsed is reported as a problem without stopping the scan. The home folder comes from `std::env::home_dir`.
- **`KeyType`:** `Ed25519` (the default), `Rsa` or `Ecdsa`, each made at `ssh-keygen`'s default size, with usual file names `id_ed25519`, `id_rsa` and `id_ecdsa`.
- **`KeyArgument`:** a key named on the command line is a fingerprint if it parses as one, and a path otherwise.
- **`NewKeyPath`:** where a new key goes.
  - A plain name goes in `~/.ssh`.
  - A path is used as given.
  - With no name, the key gets its type's usual name.
  - A `.pub` name is refused, and an existing file is never written over.

### System OpenSSH programs

`SystemProgram` finds and runs a platform's own OpenSSH program, sharing sshepherd's terminal so the program asks its own questions. Each OS plan says where it looks.

- **`SshKeygen`** runs `ssh-keygen -t <type> -f <path> [-C <comment>]`.
- **`SshAdd`** runs `ssh-add <private key>`, with `SSH_AUTH_SOCK` set to the agent's endpoint, so the key goes to the agent sshepherd checked.

Their errors:

| Error | When |
|---|---|
| `SystemRootUnknown` | Windows only |
| `ProgramMissing` | The program isn't installed. Says to install the OpenSSH client |
| `ProgramLaunch` | It couldn't be started |
| `ProgramFailed` | It stopped with a failure. Points to the program's own message, above in the terminal |

### Errors

Every crate follows the same layout, after Forksmith:
- the enum in `error/mod.rs`, and the `Result` alias in `error/result.rs`
- one `pub(crate)`, `#[track_caller]` constructor per variant, recording an `ErrorLocation`
- a `#[source]` field for wrapped errors
- `From` impls that are `#[track_caller]` and keep the upstream message

Imports alias the types by crate: `Error as CoreError`, `Error as PlatformError`, `Result as CliResult`.

The CLI turns errors the user can fix into errors that name the fix:

| From | Becomes |
|---|---|
| `ServiceDisabled` | "the SSH agent is disabled; run `sshepherd enable --elevate` first" |
| `AccessDenied { operation }` | "{operation} needs administrator rights; run it again with --elevate" |
| An agent that isn't running | "the SSH agent is {state}; run `sshepherd start` first" |
| A key the agent doesn't hold | "the SSH agent does not hold {fingerprint}; `sshepherd keys list` shows the keys it does" |
| A missing private key | "there is no private key file at {path}; `sshepherd keys list` shows your key files" |
| A new key that couldn't be added | "the new key at {path} was made but not added to the SSH agent: {why}; `sshepherd keys add {path}` adds it" |

Any other error keeps its message. `main` prints it with Display and exits with code 1.

### Dependencies

| Crate | For | Licence |
|---|---|---|
| `windows-service` 0.8 | The Windows service manager | MIT or Apache-2.0 |
| `windows-sys` 0.61 | Elevation, the console, the service's start type | MIT or Apache-2.0 |
| `sha2`, `base64ct` | Fingerprints and key data | MIT or Apache-2.0 |
| `clap` 4 | The CLI | MIT or Apache-2.0 |
| `rpassword` 7.5 | Reading the lock passphrase without showing it | Apache-2.0 |
| `zeroize` 1.9 | Wiping the passphrase | MIT or Apache-2.0 |
| `thiserror` 2 | Errors | MIT or Apache-2.0 |
| `error-location` | Errors | MIT |
| `tempfile` | Tests | MIT or Apache-2.0 |

Candidates for later:

| Crate | For |
|---|---|
| `rustix` or `nix` | User IDs under sudo (Linux, macOS) |
| `zbus` | D-Bus (Linux) |
| `directories` or `dirs` | Per-user paths, if `std::env::home_dir` stops being enough |
| `ssh-agent-lib`, `ssh-key`, `ssh-encoding` | An agent of our own (design B) |
| `interprocess`, or tokio's named pipes | The bridge's local IPC (design B) |

systemd and launchd are driven through `systemctl` and `launchctl` as subprocesses.

## Decisions

Shared decisions are listed here. OS-specific decisions are in each OS plan.

| Decision | Why |
|---|---|
| Design A first, design B later and optional | sshepherd never holds private keys while it manages the native agent. An agent of our own is security-sensitive code |
| The trait has `enable` and `disable` as well as `set_autostart` | A disabled Windows service can't be started at all, so `autostart` alone couldn't make the agent usable. Enabling (allowed to start) is separate from autostart (starts by itself) |
| `--elevate` is a visible global flag, not a hidden `__elevated` subcommand | The user chooses when to elevate, and the same command line works with or without it |
| Our own agent protocol client, not `ssh-agent-lib` | **(Reason not recorded when chosen.)** It needs only the eight messages above. `ssh-agent-lib` stays a candidate for design B |
| The system's `ssh-keygen` and `ssh-add`, not `ssh-key` | The platform's own tools read and decrypt private keys and set file permissions, so sshepherd never parses or decrypts a private key |
| `keys add` sets `SSH_AUTH_SOCK` to the endpoint it checked | The key goes to the agent sshepherd checked, even if the environment names another one |
| `keys add-new` asks for the passphrase twice: `ssh-keygen`, then `ssh-add` | Asking once would mean sshepherd holding the passphrase |
| `keys add-new` checks the agent is running before making anything | A key is never made and then left unadded because the agent was off |
| `keys remove` lists the agent's keys before removing one | A key the agent doesn't hold gets an error that says so, instead of the agent's bare refusal |
| Removing every key needs `--all` | Leaving out the key never removes everything by accident |
| `keys lock` asks twice and refuses an empty passphrase | A typing mistake can't lock the agent with a passphrase nobody knows, and an empty one locks out nobody |
| The lock passphrase lives in `zeroize` buffers, including the copy built to send it | Its memory is wiped after use |
| `keys generate` refuses if either file of the pair exists | No key is ever written over, and `ssh-keygen` never has to ask |
| `~/.ssh/config` is edited only inside a managed block between marker comments | No known Rust parser preserves the file's formatting, so the rest of the file is left alone |
| Forksmith-style errors in every crate | Each error records where it was raised, and keeps the upstream message |

## Privilege rules on every OS

- The whole program never needs admin. Only the operations each OS plan lists ask for it, and only when they run.
- Show exactly what will change before elevating, and offer `--dry-run`.
- Make every elevated operation idempotent.
- Never ask for or handle passwords. Leave them to UAC, sudo or polkit.
- Never ship a setuid binary.

## Tests that cover every OS

The 93 unit tests cover:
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
  - key arguments and finding the private key
  - where a new key goes
  - the passphrase checks
  - `generate`/`add-new` argument parsing
  - `keys list` rows
  - the error conversions and messages
  - the Windows elevation command line
- **The platform:**
  - the Windows service state and start-type mapping
  - the poll interval
  - the `ssh-keygen` and `ssh-add` command lines, including `SSH_AUTH_SOCK`

So far they've only run on Windows. Each OS plan adds its own tests and live checks.

## Order of work

Proposed. The first step on each platform is to prove what exists, then build on it.

1. **Windows: meet the definitions, then verify.** Close every gap PLAN_win.md lists, and make argument errors exit with 1. Then run every built command live at a console with a throwaway key. Settle whether the Windows agent supports locking, and whether Git for Windows' `ssh-keygen` sets usable permissions. ([PLAN_win.md](PLAN_win.md))
2. **Windows: finish the agent.** `setup`, other-agent detection, then `README_win.md`.
3. **Linux: compile and build the backend.** Compile on Linux, then `status`, `start` and `stop`, then the key commands live, then `enable`, `disable` and `autostart`. ([PLAN_linux.md](PLAN_linux.md))
4. **CI on all three runners.** Linux and Windows runners can verify the key commands against a real agent on every change.
5. **macOS: compile and build the backend.** Including running `/usr/bin` tools by full path, and Keychain. ([PLAN_macos.md](PLAN_macos.md))
6. **`config` and `env` on all three.**
7. **Other-agent detection and conflict warnings on Linux and macOS.**
8. **`--elevate`, `sudo-env` and `setup` on Linux and macOS.**
9. **Plain paths in errors, on every OS.** Today they print in Rust's debug form, with doubled backslashes on Windows.
10. **Docs:** `README_win.md` is already in step 2. Then `README_linux.md` and `README_macos.md`, then a short `README.md` that summarises them and points to each.
11. **Publishing:** give the path dependencies versions, then publish `sshepherd-core` and `sshepherd-platform` before `sshepherd`.
12. **Bridge mode on Windows** (design B).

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
- **Git:** the first commit, `c73cd81` ("Initial commit"), holds the code and these plans.
- **`SSH-TOOL-PLAN.md`** is the earlier single plan. These four plans replace it, and it's kept unchanged for reference.

## Prior art

- funtoo's `keychain` script (Unix)
- `wsl-ssh-agent` and `npiperelay` (Windows/WSL bridging)
