# sshepherd on Windows: manual test

This is a guided test of sshepherd on a real Windows machine, for you to run by hand. It tests the code against what sshepherd is **meant** to do: the [feature definitions in PLAN.md](PLAN.md#feature-definitions), with the Windows wording from [PLAN_win.md](PLAN_win.md#features). It doesn't test against what the code happens to print. Where the two differ, the test fails, and that's the point: each failure is work left to do.

Each test says:
- what the definition requires, in plain words, with a link to it
- the steps, and what the definition says you should see
- how to confirm the result with Windows' own tools, rather than trusting sshepherd
- what to do if it fails

## Problems this test already knows about

These failures were found while writing this test. They're listed here so none of them is hidden. The steps that hit them are marked **known to fail**.

1. **`start` never warns that `ssh` won't find the agent.** The definition says that when `ssh` is pointed at a different agent, `start` must say ``note: ssh won't find this agent yet; run `sshepherd config` ``. The code has no such note. And on Windows, `config` isn't built yet, so the fix the note names doesn't exist.
2. **A damaged `.pub` file gives the wrong error.** `keys remove` should say ``failed to read the public key file {path}: {reason}``. Instead it says ``skipped {path}: it is not an OpenSSH public key file``, which makes no sense for a removal. `keys add` says the same. Both errors also end with **two** code locations in brackets, where the rules allow one.

These are places where the definitions themselves are unclear or contradict each other. They're for you to decide, not for the code to guess:

3. **A conflict should come "with its fix", but the wording has none.** [Other-agent detection](PLAN.md#feature-other-agent-detection) says `status` shows a conflict with its fix. But the warning the definition words is ``warning: ssh uses {kind}, not the agent sshepherd manages``, which names no fix.
4. **"Whether it answers" is never shown.** The definition says each agent found is reported with whether it answers. `status`'s defined lines have no place to say it, and the code leaves out agents that don't answer.
5. **The "may be locked" note is wrong on Windows.** [`keys list`](PLAN.md#feature-keys-list) must say the agent may be locked when it lists no keys. The Windows agent can't be locked at all, so on Windows that note is wrong, which breaks the rule to "show the platform's real behaviour".
6. **There's no wording for "`ssh` has no agent".** When `ssh` points at an agent that doesn't exist, the definition gives no message, so `status` says nothing about it, even though it's one of the commonest real problems.

## Before you begin

### What sshepherd does

Windows has a background service, `ssh-agent`, that holds your SSH keys, so `ssh` and `git` don't ask for a key's passphrase every time. sshepherd starts and stops that service, sets whether it may start and whether it starts at boot, and adds, lists and removes the keys it holds. It also tells you when some other program, such as 1Password or Git for Windows, is the agent `ssh` is really using.

### How long it takes

The main tests take roughly an hour. The tests for other agents are optional and take about 10 minutes for each one you have installed.

### What it changes on your machine

- **It stops and restarts the agent many times.** While it's stopped, `ssh` and `git` can't use your keys.
- **It changes whether the agent may start, and whether it starts at boot,** then puts both back.
- **It removes every key the agent holds, your own included,** in [`keys remove`](#test-keys-remove). You write your keys down first, and add them back at the end.
- **It makes test files** named `sshepherd-test-…` in your `.ssh` folder and your temp folder. [Clean up](#clean-up) deletes them.
- **You approve a lot of UAC prompts.**
- **Optional steps go further:** the Pageant step edits `~/.ssh/config`, and the 1Password or Bitwarden step needs the Windows agent disabled. Each says how to undo it.

### What you need

- PowerShell 7, the `pwsh` console. Windows PowerShell 5.1 drops empty arguments, which one step needs.
- An account that can approve UAC prompts.
- Optionally: Git for Windows, PuTTY's Pageant, 1Password or Bitwarden.

### Words used here

- **The agent:** Windows' `ssh-agent` service, the one sshepherd manages.
- **The pipe:** `\\.\pipe\openssh-ssh-agent`, the address programs use to talk to the agent.
- **Fingerprint:** a key's short ID, such as `SHA256:Xb3…`, as `sshepherd keys list` shows it.
- **Standard output and standard error:** the console shows both, but they're separate. Add `2>$null` to a command to hide standard error: whatever disappears was on standard error, and whatever stays was on standard output.
- **Exit code:** `$LASTEXITCODE` after a command. 0 means it succeeded, 1 means it refused or failed.

## What to check on every command

The [rules for every feature](PLAN.md#rules-for-every-feature) apply to everything sshepherd prints. Keep them in mind on every step. A message that breaks one is a failure, even when the step is otherwise right.

- **Every message is one line,** starts in lower case, and has no full stop at the end. Prompts are the exception: they start with a capital and end with ": ".
- **Results go to standard output.** Errors, warnings, notes and prompts go to standard error.
- **Every error says what went wrong and what to do about it,** then ends with **one** place in sshepherd's code, in brackets, such as `[crates\cli\src\commands\key_argument.rs:66:21]`. Ignore the bracket when judging the wording, but include it in any report.
- **The exit code is 0 when the result you asked for holds,** including when nothing needed changing. It's 1 on any error.
- **Nothing elevates unless you give `--elevate`.** A UAC prompt for a command without `--elevate` is a failure.
- **A command that may ask something refuses at once when there's nobody to answer,** with ``{command} needs a terminal to ask for a passphrase``. It never waits forever. Piping in empty input, as `"" | sshepherd …`, stands in for "nobody at the keyboard".
- **Paths appear as Windows shows them,** with no quotes and no doubled backslashes.

These messages are shared by every command that needs a usable agent or admin rights, in their Windows wording:

| When | Message, on standard error |
|---|---|
| The agent isn't installed | ``the SSH agent is not installed; add the OpenSSH Client optional feature in Settings, under System, then Optional features`` |
| The agent is disabled | ``the SSH agent is disabled; run `sshepherd enable --elevate` first`` |
| The agent isn't running | ``the SSH agent is stopped; run `sshepherd start` first`` |
| Admin rights are needed | ``{command} needs administrator rights; run it again with --elevate`` |
| There's no terminal | ``{command} needs a terminal to ask for a passphrase`` |
| An argument is wrong | clap's own usage message. It's the one error that can run to several lines and has no code location |

## Getting ready

- [ ] Build sshepherd:

```powershell
cargo build --release
```

- [ ] Let this console run it as plain `sshepherd`. This lasts until you close the console, so set it again in any new console:

```powershell
Set-Alias sshepherd D:\git\sshepherd\target\release\sshepherd.exe
```

- [ ] Write down how the agent is set up now, so you can put it back at the end:

```powershell
Get-Service ssh-agent | Select-Object Status, StartType
```

- [ ] Write down the keys the agent holds now, with Windows' own `ssh-add`. You'll add these back at the end:

```powershell
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

The tests expect the agent to start out running and starting at boot, which is Status `Running`, StartType `Automatic`. If yours is set up differently, run these three first, and put it back in [Clean up](#clean-up):

```powershell
sshepherd enable --elevate
```

```powershell
sshepherd autostart on --elevate
```

```powershell
sshepherd start
```

> ## Tests
>
> Run the tests in order: the key tests use keys made by earlier ones. If a test fails, note it in [the results](#results) and carry on, unless the test says the later ones depend on it.
>
>> ### Test: `status`
>>
>>> #### The definition:
>>> [`status`](PLAN.md#feature-status) tells you in one look whether you have a working agent, and what to do next. It shows four things:
>>> - the agent's state (`stopped`, `starting`, `stopping` or `running`), its startup setting (`disabled`, `manual` or `automatic`), and, while it runs, its pipe
>>> - every other agent it finds
>>> - which agent `ssh` will actually use, with a warning when that isn't the Windows service
>>> - the next step, when the agent can't be used
>>>
>>> It exits with 0 whenever it could read the status, even when the agent is stopped.
>>
>>> #### Steps:
>>> - [ ] Run `sshepherd status`. With the agent running and no other agent installed, the definition gives two lines on standard output:
>>>
>>> ```text
>>> running (automatic) at \\.\pipe\openssh-ssh-agent
>>> ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
>>> ```
>>>
>>> - [ ] Confirm the state and startup setting with Windows: `Get-Service ssh-agent` shows Status `Running` and StartType `Automatic`.
>>> - [ ] Confirm the pipe with Windows. This prints one entry while the agent runs, and nothing when it doesn't:
>>>
>>> ```powershell
>>> Get-ChildItem \\.\pipe\ | Where-Object Name -eq 'openssh-ssh-agent'
>>> ```
>>>
>>> - [ ] Confirm that `ssh` really uses that pipe. `ssh` takes the `IdentityAgent` setting first, then the `SSH_AUTH_SOCK` variable, then the pipe. Both of these should print nothing, leaving the pipe:
>>>
>>> ```powershell
>>> ssh -G sshepherd.invalid | Select-String '^identityagent'
>>> ```
>>>
>>> ```powershell
>>> $env:SSH_AUTH_SOCK
>>> ```
>>>
>>> - [ ] Confirm that the program on the pipe is the Windows service, and not something else using the same name. These two print the same process ID when the service's `ssh-agent` is the only one running. This is a weaker check than the one sshepherd makes, which asks Windows which process serves the pipe, but PowerShell has no command for that:
>>>
>>> ```powershell
>>> (Get-CimInstance Win32_Service -Filter "Name='ssh-agent'").ProcessId
>>> ```
>>>
>>> ```powershell
>>> Get-Process ssh-agent | Select-Object Id
>>> ```
>>>
>>> - [ ] Check what isn't printed:
>>>   - **No `next:` line,** because the agent is usable.
>>>   - **No `also found:` line,** which is right only if no other agent is running. This should list only the service's `ssh-agent`: `Get-Process ssh-agent, pageant, 1Password, Bitwarden -ErrorAction SilentlyContinue`.
>>>   - **No `warning:` line,** because `ssh` uses the Windows service.
>>> - [ ] `$LASTEXITCODE` is 0.
>>>
>>> The stopped and disabled cases are checked in [`stop`](#test-stop) and [`enable` and `disable`](#test-enable-and-disable), and other agents in [other-agent detection](#test-other-agent-detection).
>>
>>> #### If it fails:
>>> if `status` and Windows disagree, stop and report it. Every later test reads `status`.
>
>> ### Test: arguments, help and version
>>
>>> #### The definition:
>>> an argument error gives clap's usage message on standard error, with exit code 1 (the [rules](PLAN.md#rules-for-every-feature)). Help and version requests succeed.
>>
>>> #### Steps:
>>> - [ ] `sshepherd --help` lists `status`, `start`, `stop`, `enable`, `disable`, `autostart` and `keys`, and the `--elevate` option, each described clearly enough to use without this doc. `$LASTEXITCODE` is 0.
>>> - [ ] `sshepherd keys --help` lists `list`, `add`, `remove`, `lock`, `unlock`, `generate` and `add-new`, each described.
>>> - [ ] `sshepherd --version` prints the name and version. `$LASTEXITCODE` is 0.
>>> - [ ] `sshepherd frobnicate` prints clap's usage message, and `$LASTEXITCODE` is **1**. clap's own default is 2, so 2 means the rule isn't kept.
>>> - [ ] `sshepherd autostart`, with its `on` or `off` missing, prints clap's message naming what's missing. `$LASTEXITCODE` is 1.
>>> - [ ] Run `sshepherd frobnicate 2>$null`. Nothing shows, because the usage message belongs on standard error.
>>
>>> #### If it fails:
>>> note the command and carry on.
>
>> ### Test: `--elevate`
>>
>>> #### The definition:
>>> [`--elevate`](PLAN.md#feature---elevate) runs one command with admin rights, so you don't have to open an admin console. Without admin rights, it asks through the UAC prompt and runs the same command with them. The output appears **in the same console**, and the exit code is the elevated command's own. With admin rights already, it just runs the command. A declined prompt gives ``the administrator prompt was declined``, with exit code 1. Commands that need admin and don't get it refuse with the shared needs-admin message.
>>
>>> #### Steps:
>>> - [ ] Run `sshepherd stop` without `--elevate`. No UAC prompt appears. It refuses on standard error with ``stop needs administrator rights; run it again with --elevate``, and `$LASTEXITCODE` is 1. `Get-Service ssh-agent` still shows `Running`.
>>> - [ ] Run `sshepherd stop --elevate`, and approve the prompt. The result appears in **this** console, not a new window, and `$LASTEXITCODE` is 0. Windows agrees: `Get-Service ssh-agent` shows `Stopped`.
>>> - [ ] Run `sshepherd start`, which needs no admin rights on Windows.
>>> - [ ] Run `sshepherd stop --elevate` again, and choose **No**. It says ``the administrator prompt was declined``, and `$LASTEXITCODE` is 1. The agent is still running.
>>> - [ ] Check that the elevated command's exit code is passed back. `sshepherd start --elevate`, approved, while the agent runs, gives 0. The failing case is in [`autostart`](#test-autostart), where an elevated command that refuses gives 1.
>>> - [ ] Check that the elevated copy sees your keys, not another account's. Run `sshepherd keys list`, then `sshepherd keys list --elevate`. Both show the same keys.
>>> - [ ] Open a console with **Run as administrator**, set the alias, and run `sshepherd status --elevate`. No prompt appears, and the status prints as usual. Close that console.
>>
>>> #### If it fails:
>>> if the output appears in another window, the later tests still work, but you'll have to read the other window. If the agent is left stopped, run `sshepherd start`.
>
>> ### Test: `start`
>>
>>> #### The definition:
>>> [`start`](PLAN.md#feature-start) gets the agent running:
>>> - If it's already running, it says so with its pipe, and succeeds.
>>> - Otherwise it starts the agent, waits until it accepts connections, and says it started, with its pipe.
>>> - If `ssh` won't find this agent, because `SSH_AUTH_SOCK` or `IdentityAgent` points somewhere else, it says how to fix that.
>>>
>>> It refuses a disabled agent, as checked in [`enable` and `disable`](#test-enable-and-disable).
>>
>>> #### Steps:
>>> - [ ] With the agent running, `sshepherd start` says ``the SSH agent is already running at \\.\pipe\openssh-ssh-agent``. `$LASTEXITCODE` is 0.
>>> - [ ] Run `sshepherd stop --elevate`, then `sshepherd start`. It says ``started the SSH agent at \\.\pipe\openssh-ssh-agent``. Windows agrees: `Get-Service ssh-agent` shows `Running`, and the pipe check from [`status`](#test-status) prints its entry.
>>> - [ ] Right after `start`, `sshepherd keys list` answers. That shows the agent was accepting connections by the time `start` said it had started.
>>> - [ ] **Known to fail:** point `ssh` at another agent, then restart the agent:
>>>
>>> ```powershell
>>> $env:SSH_AUTH_SOCK = '\\.\pipe\sshepherd-test-nothing'
>>> ```
>>>
>>> Run `sshepherd stop --elevate`, then `sshepherd start`. Because `ssh` in this console now looks somewhere else, the definition requires this note on standard error after the started line: ``note: ssh won't find this agent yet; run `sshepherd config` ``. Today no note appears. Put the variable back:
>>>
>>> ```powershell
>>> Remove-Item Env:SSH_AUTH_SOCK
>>> ```
>>
>>> #### If it fails:
>>> if the agent won't start, check `Get-Service ssh-agent`. If it shows `Disabled`, run `sshepherd enable --elevate`, then `sshepherd start`.
>
>> ### Test: `stop`
>>
>>> #### The definition:
>>> [`stop`](PLAN.md#feature-stop) stops the agent, waits until it has stopped, and says what happened to its keys on this OS. On Windows the keys are kept, and come back when it starts. If it's already stopped, it says so, and succeeds.
>>
>>> #### Steps:
>>> - [ ] Run `sshepherd stop --elevate`. It says ``stopped the SSH agent; its keys are kept, and come back when it starts``, and `$LASTEXITCODE` is 0.
>>> - [ ] Run `sshepherd status`. The definition gives the state, the startup setting, and the next step:
>>>
>>> ```text
>>> stopped (automatic)
>>> next: run `sshepherd start`
>>> ```
>>>
>>> There's no `ssh uses:` line, because nothing answers on the pipe (see [question 6](#problems-this-test-already-knows-about)). `$LASTEXITCODE` is still 0, because `status` could read the status.
>>> - [ ] Windows agrees: `Get-Service ssh-agent` shows `Stopped` and `Automatic`, and the pipe check prints nothing.
>>> - [ ] Run `sshepherd stop --elevate` again. It says ``the SSH agent is already stopped``, and `$LASTEXITCODE` is 0.
>>> - [ ] While it's stopped, run each of these. Each should refuse with the shared not-running message, ``the SSH agent is stopped; run `sshepherd start` first``, and exit with 1. None should ask for anything first:
>>>   - `sshepherd keys add`
>>>   - `sshepherd keys remove --all`
>>>   - `sshepherd keys lock`
>>>   - `sshepherd keys unlock`
>>>   - `sshepherd keys add-new sshepherd-test-d`
>>>
>>>   After the last one, `Test-Path "$HOME\.ssh\sshepherd-test-d"` is `False`.
>>> - [ ] Run `sshepherd keys list`. It still lists your key files, gives the not-running message on standard error, and `$LASTEXITCODE` is **0**.
>>> - [ ] Run `sshepherd start`.
>>>
>>> Whether the keys really come back is checked in [keys survive a restart](#test-keys-survive-a-restart).
>>
>>> #### If it fails:
>>> run `sshepherd start` before going on.
>
>> ### Test: `enable` and `disable`
>>
>>> #### The definition:
>>> [`enable`](PLAN.md#feature-enable) and [`disable`](PLAN.md#feature-disable) change only whether the agent may start:
>>> - **`enable`** doesn't start the agent and doesn't change autostart. It says it's enabled, and that `sshepherd start` starts it.
>>> - **`disable`** leaves a running agent running, says so, and says that `sshepherd stop` stops it. It never discards keys.
>>> - **Both** say when there was nothing to change, and succeed.
>>>
>>> Every command that needs a usable agent refuses a disabled one, naming `sshepherd enable --elevate`.
>>
>>> #### Steps:
>>> - [ ] Run `sshepherd disable` without `--elevate`. It refuses with ``disable needs administrator rights; run it again with --elevate``.
>>> - [ ] Run `sshepherd disable --elevate`, with the agent running. It says ``disabled the SSH agent; it keeps running until `sshepherd stop` stops it``.
>>> - [ ] Run `sshepherd status`. It says ``running (disabled) at \\.\pipe\openssh-ssh-agent``, with no `next:` line, because a running agent is still usable. Windows agrees: `Running`, `Disabled`.
>>> - [ ] Run `sshepherd keys list`. Your keys are all still in the agent: disabling discards none.
>>> - [ ] Run `sshepherd disable`. It says ``the SSH agent is already disabled``, with no prompt and exit code 0.
>>> - [ ] Run `sshepherd stop --elevate`, then `sshepherd status`:
>>>
>>> ```text
>>> stopped (disabled)
>>> next: run `sshepherd enable --elevate`
>>> ```
>>>
>>> - [ ] Run each of these while the agent is disabled and stopped. Each should refuse with ``the SSH agent is disabled; run `sshepherd enable --elevate` first`` and exit with 1:
>>>   - `sshepherd start`
>>>   - `sshepherd autostart on --elevate`
>>>   - `sshepherd keys add`
>>>   - `sshepherd keys remove --all`
>>>   - `sshepherd keys lock`
>>>   - `sshepherd keys add-new sshepherd-test-d`
>>>
>>>   After the last one, nothing is made.
>>> - [ ] Run `sshepherd keys list`. It still lists your key files, gives the disabled message on standard error, and exits with 0.
>>> - [ ] Run `sshepherd enable --elevate`. It says ``enabled the SSH agent; `sshepherd start` starts it``, and doesn't start the agent.
>>> - [ ] Run `sshepherd status`. It says ``stopped (manual)``, then ``next: run `sshepherd start` ``. Windows agrees: `Stopped`, `Manual`. `enable` hasn't turned autostart on.
>>> - [ ] Run `sshepherd enable`. It says ``the SSH agent is already enabled``, with no prompt.
>>> - [ ] Run `sshepherd start`.
>>
>>> #### If it fails:
>>> whatever happened, make sure the agent ends up enabled and running before going on.
>
>> ### Test: `autostart`
>>
>>> #### The definition:
>>> [`autostart`](PLAN.md#feature-autostart) chooses whether the agent starts by itself at boot (`on`), or only when asked (`off`). It says what it set, or that it was already set. It refuses a disabled agent, naming `sshepherd enable --elevate`. Windows has a separate setting for this, so both `on` and `off` work.
>>
>>> #### Steps:
>>> - [ ] With the agent enabled, not starting at boot (`Manual`, as [`enable` and `disable`](#test-enable-and-disable) left it), run `sshepherd autostart on --elevate`. It says ``turned autostart on: the SSH agent now starts by itself``. Windows agrees: `Automatic`.
>>> - [ ] Run `sshepherd autostart on`, without `--elevate`. It says ``the SSH agent already starts by itself``, with no prompt and exit code 0.
>>> - [ ] Run `sshepherd autostart off`, without `--elevate`. It refuses with the needs-admin message.
>>> - [ ] Run `sshepherd autostart off --elevate`. It says ``turned autostart off: the SSH agent now starts only when asked``. Windows agrees: `Manual`. The agent keeps running.
>>> - [ ] Run `sshepherd autostart off`. It says ``the SSH agent already starts only when asked``.
>>> - [ ] Check the refusal, and that an elevated failure passes its exit code back. Run `sshepherd disable --elevate`, then `sshepherd autostart on --elevate`, approving both. The second refuses with ``the SSH agent is disabled; run `sshepherd enable --elevate` first``, and `$LASTEXITCODE` is **1**. Windows still shows `Disabled`, because `autostart` must not enable the agent itself.
>>> - [ ] Put it back: `sshepherd enable --elevate`, then `sshepherd autostart on --elevate`. `sshepherd status` says ``running (automatic) at \\.\pipe\openssh-ssh-agent``.
>>
>>> #### If it fails:
>>> make sure the last step leaves the agent running, enabled and starting at boot.
>
>> ### Test: `keys generate`
>>
>>> #### The definition:
>>> [`keys generate`](PLAN.md#feature-keys-generate) makes a new key pair with Windows' own `ssh-keygen`, which asks for the passphrase:
>>> - **Names:** a plain name goes in `~/.ssh`, a path is used as given, and no name gives the usual name for the type.
>>> - **Type and comment:** the type is Ed25519 unless `--type` says otherwise, and the help says when to pick another. With no `--comment`, the comment is `ssh-keygen`'s default, your user and computer name.
>>> - **Output:** it says the new key, both file paths, which to keep secret and which to give to servers, and the next step.
>>> - **Never:** it never writes over a file, never adds the key to the agent, and doesn't need the agent running.
>>
>>> #### Steps:
>>> - [ ] Run `sshepherd keys generate --help`. It says what each `--type` is for, and when to pick it.
>>> - [ ] Make a key with no passphrase. Press Enter twice when `ssh-keygen` asks:
>>>
>>> ```powershell
>>> sshepherd keys generate sshepherd-test-a --comment "sshepherd test a"
>>> ```
>>>
>>> The definition gives four lines on standard output:
>>>
>>> ```text
>>> created <fingerprint> sshepherd test a (ssh-ed25519)
>>>   private key, keep it secret: C:\Users\<you>\.ssh\sshepherd-test-a
>>>   public key, give it to servers and sites such as GitHub: C:\Users\<you>\.ssh\sshepherd-test-a.pub
>>>   next: run `sshepherd keys add C:\Users\<you>\.ssh\sshepherd-test-a`
>>> ```
>>>
>>> - [ ] Confirm with Windows' own `ssh-keygen` that the file holds that key. It shows the same fingerprint and comment:
>>>
>>> ```powershell
>>> & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-a.pub"
>>> ```
>>>
>>> - [ ] Confirm the private key has the permissions `ssh` requires: only you, `SYSTEM` and `Administrators` are listed:
>>>
>>> ```powershell
>>> icacls "$HOME\.ssh\sshepherd-test-a"
>>> ```
>>>
>>> - [ ] Confirm it wasn't added to the agent: `sshepherd keys list` shows it as `not in agent`.
>>> - [ ] Make a key **with** a passphrase, typed twice:
>>>
>>> ```powershell
>>> sshepherd keys generate sshepherd-test-p --comment "sshepherd test p"
>>> ```
>>>
>>> - [ ] Make an ECDSA key with an empty comment. The first line is ``created <fingerprint> (ecdsa-sha2-nistp256)``, with no comment and a single space before the bracket:
>>>
>>> ```powershell
>>> sshepherd keys generate sshepherd-test-e --type ecdsa --comment ""
>>> ```
>>>
>>> - [ ] Make an RSA key at a full path, with no `--comment`. The files go exactly there, and the comment is your user and computer name:
>>>
>>> ```powershell
>>> sshepherd keys generate "$env:TEMP\sshepherd-test-r" --type rsa
>>> ```
>>>
>>> - [ ] Stop the agent (`sshepherd stop --elevate`), make another key, `sshepherd keys generate sshepherd-test-s`, pressing Enter twice, then start the agent (`sshepherd start`). The key is made, because `generate` doesn't need the agent.
>>> - [ ] Run `sshepherd keys generate sshepherd-test-a` again. It refuses before `ssh-keygen` asks anything: ``C:\Users\<you>\.ssh\sshepherd-test-a already exists, so no key was made; give the new key another name, such as `github` ``. Both files are unchanged.
>>> - [ ] Run `sshepherd keys generate sshepherd-test-x.pub`. It refuses: ``sshepherd-test-x.pub names a public key; give the private key's name, without .pub, and the .pub is made beside it``.
>>> - [ ] Run the line below. It refuses at once with ``keys generate needs a terminal to ask for a passphrase``, and `Test-Path "$HOME\.ssh\sshepherd-test-x"` is `False`:
>>>
>>> ```powershell
>>> "" | sshepherd keys generate sshepherd-test-x
>>> ```
>>
>>> #### If it fails:
>>> later tests need `sshepherd-test-a`, `-p`, `-e` and the RSA key. Make any that are missing with Windows' `ssh-keygen`, and note the failure.
>
>> ### Test: `keys list`
>>
>>> #### The definition:
>>> [`keys list`](PLAN.md#feature-keys-list) shows one table of the key files in `~/.ssh` and the keys the agent holds, matched by fingerprint. Each row says:
>>> - whether the agent holds the key
>>> - its fingerprint, comment and type
>>> - its file, or ``(no matching key file)``
>>>
>>> It also covers the edge cases:
>>> - **Problem files** are listed after the table, and never stop it.
>>> - **An agent that isn't running:** the files are still listed, with a note saying how to start it.
>>> - **Nothing found:** it says so, and where it looked.
>>
>>> #### Steps:
>>> - [ ] Run `sshepherd keys list`. Each test key in `.ssh` has a row like this. The status is padded to the width of `not in agent`, then two spaces, the key, two spaces, and the file:
>>>
>>> ```text
>>> not in agent  <fingerprint> sshepherd test a (ssh-ed25519)  C:\Users\<you>\.ssh\sshepherd-test-a
>>> ```
>>>
>>> - [ ] Each fingerprint matches what Windows' `ssh-keygen -lf` prints for that `.pub` file.
>>> - [ ] Put a damaged public key file in `.ssh`, then run `sshepherd keys list`. The table still shows, then standard error gets ``skipped C:\Users\<you>\.ssh\sshepherd-test-bad.pub: it is not an OpenSSH public key file``. `$LASTEXITCODE` is 0. Leave the file there for [`keys remove`](#test-keys-remove).
>>>
>>> ```powershell
>>> Set-Content "$HOME\.ssh\sshepherd-test-bad.pub" "not a key"
>>> ```
>>>
>>> - [ ] If the agent holds no keys, standard error gets ``note: the SSH agent lists no keys; if it's locked, `sshepherd keys unlock` unlocks it``. That's the definition, but see [question 5](#problems-this-test-already-knows-about): the Windows agent can't be locked.
>>>
>>> The "nothing found" message, ``no keys in the SSH agent, and no public key files in C:\Users\<you>\.ssh``, shows only with no key files at all, and would need you to empty your `.ssh` folder, so it isn't tested here. The not-running and disabled cases are in [`stop`](#test-stop) and [`enable` and `disable`](#test-enable-and-disable).
>>
>>> #### If it fails:
>>> note it and carry on.
>
>> ### Test: `keys add`
>>
>>> #### The definition:
>>> [`keys add`](PLAN.md#feature-keys-add) puts a key into the agent with Windows' own `ssh-add`:
>>> 1. It checks that the agent is usable.
>>> 2. It finds the key from its file, its `.pub` or its fingerprint. With no key named, it adds the standard files that exist: `id_ed25519`, `id_ecdsa` and `id_rsa`.
>>> 3. A key the agent already holds is reported and skipped, so nobody types a passphrase for nothing.
>>> 4. The key goes to the agent sshepherd checked, **whatever `SSH_AUTH_SOCK` says**.
>>> 5. It says the key was added, as `keys list` shows it, and that on Windows the agent keeps it until it's removed.
>>>
>>> A wrong passphrase shows `ssh-add`'s own message, then how to try again.
>>
>>> #### Steps:
>>> - [ ] Add by private key file. It says ``added <fingerprint> sshepherd test a (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it``:
>>>
>>> ```powershell
>>> sshepherd keys add "$HOME\.ssh\sshepherd-test-a"
>>> ```
>>>
>>> - [ ] Run the same command again. It says ``the SSH agent already holds <fingerprint> sshepherd test a (ssh-ed25519)``, `ssh-add` doesn't run, and `$LASTEXITCODE` is 0.
>>> - [ ] Add by fingerprint: copy `sshepherd-test-e`'s from `keys list`, then run `sshepherd keys add <fingerprint>`.
>>> - [ ] Add by `.pub` file, for the key outside `.ssh`:
>>>
>>> ```powershell
>>> sshepherd keys add "$env:TEMP\sshepherd-test-r.pub"
>>> ```
>>>
>>> - [ ] Check that the key goes to the agent sshepherd checked, even when `SSH_AUTH_SOCK` points elsewhere:
>>>
>>> ```powershell
>>> $env:SSH_AUTH_SOCK = '\\.\pipe\sshepherd-test-nothing'
>>> ```
>>>
>>> Run `sshepherd keys add "$HOME\.ssh\sshepherd-test-s"`. It's added, not refused. Put the variable back:
>>>
>>> ```powershell
>>> Remove-Item Env:SSH_AUTH_SOCK
>>> ```
>>>
>>> Windows' `ssh-add -l`, shown in the last step of this test, then lists `sshepherd-test-s`.
>>> - [ ] Add the passphrase key with `sshepherd keys add "$HOME\.ssh\sshepherd-test-p"`. Type a **wrong** passphrase. `ssh-add` says the passphrase is wrong and asks again. Press Enter without typing. `ssh-add`'s own message shows, then sshepherd's error, and `$LASTEXITCODE` is 1:
>>>
>>> ```text
>>> ssh-add stopped with exit code: 1; its message above says why, and `sshepherd keys add C:\Users\<you>\.ssh\sshepherd-test-p` tries again
>>> ```
>>>
>>> - [ ] Run the command that error gives, and type the right passphrase. It's added.
>>> - [ ] Name a file that doesn't exist. It says ``there is no private key file at C:\Users\<you>\.ssh\sshepherd-test-missing; `sshepherd keys list` shows your key files``:
>>>
>>> ```powershell
>>> sshepherd keys add "$HOME\.ssh\sshepherd-test-missing"
>>> ```
>>>
>>> - [ ] Name a fingerprint no file has. It says ``no key file in C:\Users\<you>\.ssh has the fingerprint SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA; give the key file's path instead``:
>>>
>>> ```powershell
>>> sshepherd keys add SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA
>>> ```
>>>
>>> - [ ] Run `sshepherd keys add` with no key. If none of `id_ed25519`, `id_ecdsa` and `id_rsa` is in `.ssh`, it says ``no standard key files in C:\Users\<you>\.ssh; `sshepherd keys generate` makes one``, and exits with 1. If some exist, it adds each one the agent doesn't hold, and says ``the SSH agent already holds …`` for the rest.
>>> - [ ] **Known to fail:** add the damaged key from [`keys list`](#test-keys-list). Make a private file beside it with `Set-Content "$HOME\.ssh\sshepherd-test-bad" "x"`, then run `sshepherd keys add "$HOME\.ssh\sshepherd-test-bad"`. It should refuse with an error that says what's wrong with the file and what to do, ending in one code location. Today it says ``skipped …: it is not an OpenSSH public key file``, with two code locations.
>>> - [ ] Check the no-terminal case. First take a key out with `sshepherd keys remove "$HOME\.ssh\sshepherd-test-a"`. Then this refuses at once with ``keys add needs a terminal to ask for a passphrase``:
>>>
>>> ```powershell
>>> "" | sshepherd keys add "$HOME\.ssh\sshepherd-test-a"
>>> ```
>>>
>>> - [ ] Add it back with `sshepherd keys add "$HOME\.ssh\sshepherd-test-a"`.
>>> - [ ] Run `sshepherd keys list`. `sshepherd-test-a`, `-e`, `-p` and `-s` are `in agent`. The RSA key shows as `in agent` with ``(no matching key file)``, because its file isn't in `.ssh`.
>>> - [ ] Windows' own `ssh-add` lists the same five test keys, plus any of your own keys you wrote down in [Getting ready](#getting-ready):
>>>
>>> ```powershell
>>> & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
>>> ```
>>
>>> #### If it fails:
>>> add any missing key with Windows' `ssh-add`, so the later tests have it, and note the failure.
>
>> ### Test: keys survive a restart
>>
>>> #### The definition:
>>> [`stop`](PLAN.md#feature-stop) says that on Windows the keys are kept, and come back when the agent starts. [`keys add`](PLAN.md#feature-keys-add) says the agent keeps a key until it's removed. Both promises are checked here.
>>
>>> #### Steps:
>>> - [ ] Write down what Windows' `ssh-add -l` lists now: the five test keys, and any of your own.
>>> - [ ] Run `sshepherd stop --elevate`, then `sshepherd start`.
>>> - [ ] `sshepherd keys list` shows the same keys `in agent`, and Windows' `ssh-add -l` lists exactly the ones you wrote down.
>>
>>> #### If it fails:
>>> report it: both `stop` and `keys add` promised otherwise. Add the keys again before going on.
>
>> ### Test: `keys add-new`
>>
>>> #### The definition:
>>> [`keys add-new`](PLAN.md#feature-keys-add-new) makes a key exactly as `keys generate` does, then adds it exactly as `keys add` does:
>>> - **It checks the agent first,** before anything is made.
>>> - **You type the passphrase twice,** once to protect the key and once to add it. The help says why: sshepherd never holds the passphrase itself.
>>> - **If adding fails,** the key stays on disk, and the error gives the `sshepherd keys add` command for it.
>>
>>> #### Steps:
>>> - [ ] Run `sshepherd keys add-new --help`. It says why the passphrase is asked for twice.
>>> - [ ] Make and add a key with a passphrase. `ssh-keygen` asks twice, then `ssh-add` asks once. You see `keys generate`'s four lines, then `keys add`'s ``added …; the agent keeps it until `sshepherd keys remove` removes it``:
>>>
>>> ```powershell
>>> sshepherd keys add-new sshepherd-test-b --comment "sshepherd test b"
>>> ```
>>>
>>> - [ ] Make one that can't be added. Run `sshepherd keys add-new sshepherd-test-c`, choose a passphrase for `ssh-keygen`, then press Enter without typing when `ssh-add` asks. You see the four lines, then this error, and `$LASTEXITCODE` is 1:
>>>
>>> ```text
>>> the new key at C:\Users\<you>\.ssh\sshepherd-test-c was made but not added to the SSH agent: {reason}; `sshepherd keys add C:\Users\<you>\.ssh\sshepherd-test-c` adds it
>>> ```
>>>
>>> Both files of `sshepherd-test-c` exist, and `ssh-add -l` doesn't list it.
>>> - [ ] Check the no-terminal case. `"" | sshepherd keys add-new sshepherd-test-d` refuses at once with ``keys add-new needs a terminal to ask for a passphrase``, and nothing is made.
>>>
>>> The stopped and disabled cases were checked in [`stop`](#test-stop) and [`enable` and `disable`](#test-enable-and-disable).
>>
>>> #### If it fails:
>>> note it and carry on. [Clean up](#clean-up) removes any test keys left behind.
>
>> ### Test: `keys remove`
>>
>>> #### The definition:
>>> [`keys remove`](PLAN.md#feature-keys-remove) takes keys out of the agent, and never touches key files:
>>> - **One key:** if the agent doesn't hold it, there's an error naming `keys list`. Otherwise it's removed, and it says ``removed`` with the key.
>>> - **`--all`:** it removes every key, and says so. Leaving out the key never removes everything, and `--all` can't be combined with a key.
>>> - **On Windows,** the output says the removal is permanent, because the agent stores keys across restarts.
>>
>>> #### Steps:
>>> - [ ] Remove by fingerprint: `sshepherd keys remove <fingerprint of sshepherd-test-e>`. It says ``removed <fingerprint> (ecdsa-sha2-nistp256); it won't come back when the agent restarts``.
>>> - [ ] Run it again. It says ``the SSH agent does not hold <fingerprint>; `sshepherd keys list` shows the keys it does``, and `$LASTEXITCODE` is 1.
>>> - [ ] Remove by private key file, and by `.pub` file:
>>>
>>> ```powershell
>>> sshepherd keys remove "$HOME\.ssh\sshepherd-test-b"
>>> ```
>>>
>>> ```powershell
>>> sshepherd keys remove "$HOME\.ssh\sshepherd-test-p.pub"
>>> ```
>>>
>>> - [ ] The key files are untouched: `Test-Path "$HOME\.ssh\sshepherd-test-b"` and `Test-Path "$HOME\.ssh\sshepherd-test-p.pub"` are both `True`.
>>> - [ ] **Known to fail:** remove by the damaged file from [`keys list`](#test-keys-list), with `sshepherd keys remove "$HOME\.ssh\sshepherd-test-bad.pub"`. The definition gives ``failed to read the public key file C:\Users\<you>\.ssh\sshepherd-test-bad.pub: {reason}``, with exit code 1. Today it says ``skipped …: it is not an OpenSSH public key file``, with two code locations.
>>> - [ ] Run `sshepherd keys remove` with no key. clap says a key is needed, `$LASTEXITCODE` is 1, and `ssh-add -l` shows nothing was removed.
>>> - [ ] Run `sshepherd keys remove "$HOME\.ssh\sshepherd-test-a" --all`. clap says they can't be combined, and nothing is removed.
>>> - [ ] Run `sshepherd stop --elevate`, then `sshepherd start`. The keys removed above stay out of the agent: `ssh-add -l` doesn't list them.
>>> - [ ] **This removes your own keys too.** Make sure you wrote them down in [Getting ready](#getting-ready). Run `sshepherd keys remove --all`. It says ``removed every key from the SSH agent; it won't come back when the agent restarts``.
>>> - [ ] Windows' `ssh-add -l` says the agent has no identities.
>>> - [ ] Run `sshepherd keys remove --all` again, on the empty agent. It says the same, and `$LASTEXITCODE` is 0, because the result you asked for holds.
>>
>>> #### If it fails:
>>> note it. Windows' `ssh-add -d <file>` removes one key, and `ssh-add -D` removes all of them.
>
>> ### Test: `keys lock` and `keys unlock`
>>
>>> #### The definition:
>>> [`keys lock`](PLAN.md#feature-keys-lock) and [`keys unlock`](PLAN.md#feature-keys-unlock):
>>> - **Order:** they check the agent first, then ask for the passphrase without showing it. `lock` asks twice and `unlock` once.
>>> - **`lock`'s own refusals:** an empty passphrase, or two that differ.
>>> - **An agent that doesn't handle locking at all** is refused plainly, with ``the SSH agent doesn't support locking``.
>>>
>>> [PLAN_win.md](PLAN_win.md#feature-keys-lock-keys-unlock) says the Windows agent is such an agent: it hangs up when asked. So on Windows both commands always fail, with exit code 1.
>>
>>> #### Steps:
>>> - [ ] Run `sshepherd keys lock`. The prompts appear on standard error, one at a time, exactly ``Passphrase to lock the SSH agent: `` and ``Type it again: ``. What you type doesn't show. Type the same passphrase twice. It says ``the SSH agent doesn't support locking``, and `$LASTEXITCODE` is 1.
>>> - [ ] Confirm the refusal comes from the agent, not from sshepherd. Windows' own `ssh-add` fails to lock it too, whatever passphrase you give it:
>>>
>>> ```powershell
>>> & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -x
>>> ```
>>>
>>> - [ ] The agent still works afterwards: `sshepherd status` says `running`, and `sshepherd keys list` answers.
>>> - [ ] Run `sshepherd keys lock`, and press Enter at both prompts. It says ``an empty passphrase is not allowed, so the SSH agent was not locked``.
>>> - [ ] Run `sshepherd keys lock`, and type two different passphrases. It says ``the two passphrases differ, so the SSH agent was not locked``.
>>> - [ ] Run `sshepherd keys unlock`. It asks ``Passphrase to unlock the SSH agent: `` once, then says ``the SSH agent doesn't support locking``.
>>> - [ ] Check the no-terminal case. `"" | sshepherd keys lock` refuses at once with ``keys lock needs a terminal to ask for a passphrase``, and no prompt appears. `"" | sshepherd keys unlock` gives the same, naming `keys unlock`.
>>>
>>> Locking a stopped or disabled agent was checked in [`stop`](#test-stop) and [`enable` and `disable`](#test-enable-and-disable).
>>
>>> #### If it fails:
>>> if `keys lock` says it locked the agent, report it, and check that `ssh-add -l` still answers.
>
>> ### Test: other-agent detection
>>
>>> #### The definition:
>>> [other-agent detection](PLAN.md#feature-other-agent-detection) finds every SSH agent present for you, so you can see why `ssh` uses the agent it does. `status` shows:
>>> - **Each other agent:** one ``also found: {kind} at {endpoint}`` line.
>>> - **The one `ssh` uses:** ``ssh uses: {kind} at {endpoint}``.
>>> - **A conflict,** when that isn't the Windows service: ``warning: ssh uses {kind}, not the agent sshepherd manages``, on standard error.
>>>
>>> Detection never changes, stops or takes over another agent. Finding other agents doesn't change `status`'s exit code of 0. See [questions 3, 4 and 6](#problems-this-test-already-knows-about) before judging these.
>>>
>>> Run the parts for the programs you have, and skip the rest.
>>
>>> #### Git for Windows' agent:
>>> - [ ] In **Git Bash**, start Git's agent, then run sshepherd from the same window:
>>>
>>> ```text
>>> eval "$(ssh-agent -s)"
>>> /d/git/sshepherd/target/release/sshepherd.exe status
>>> ```
>>>
>>> In that window `SSH_AUTH_SOCK` points at Git's agent, so the definition gives:
>>>
>>> ```text
>>> running (automatic) at \\.\pipe\openssh-ssh-agent
>>> also found: Git for Windows' ssh-agent at C:\Users\<you>\AppData\Local\Temp\ssh-XXXXXXXX\agent.NNNN
>>> ssh uses: Git for Windows' ssh-agent at C:\Users\<you>\AppData\Local\Temp\ssh-XXXXXXXX\agent.NNNN
>>> warning: ssh uses Git for Windows' ssh-agent, not the agent sshepherd manages
>>> ```
>>>
>>> - [ ] Confirm with Windows that there are two agents: `Get-Process ssh-agent | Select-Object Id, Path` shows a second `ssh-agent` from Git's folder.
>>> - [ ] Git's agent is untouched: in Git Bash, `ssh-add -l` still answers.
>>> - [ ] In **PowerShell**, where `SSH_AUTH_SOCK` isn't set, `sshepherd status` still shows the `also found:` line for Git's agent. `ssh uses:` names the Windows service, with no warning.
>>> - [ ] In Git Bash, `kill -9 $SSH_AGENT_PID` kills the agent and leaves its file behind. `sshepherd status` in PowerShell no longer lists it, because nothing answers there (see question 4).
>>> - [ ] In Git Bash, run `eval "$(ssh-agent -s)"`, then `ssh-agent -k`, to leave no agent running.
>>>
>>> If Git's agent doesn't show up in Git Bash, note what `cmd //c echo %SSH_AUTH_SOCK%` prints there. If it shows up in Git Bash but not in PowerShell, Git Bash's `/tmp` may not be your Windows temp folder; note that too.
>>
>>> #### Pageant (PuTTY's agent):
>>> - [ ] Start `pageant.exe`. `sshepherd status` adds ``also found: Pageant at \\.\pipe\pageant.<you>.<hash>``. `ssh uses:` still names the Windows service.
>>> - [ ] Confirm with Windows: `Get-ChildItem \\.\pipe\ | Where-Object Name -like 'pageant*'` shows the same pipe.
>>> - [ ] Optional: point `ssh` at Pageant. Put the `IdentityAgent` line that `pageant --openssh-config` gives under `Host *` in `~/.ssh/config`. `sshepherd status` then says ``ssh uses: Pageant at …``, with the warning. **Take the line out afterwards.**
>>
>>> #### `SSH_AUTH_SOCK` pointing at nothing:
>>> - [ ] Run the line below, then `sshepherd status`. You see the first line and nothing about `ssh`. The definition gives no wording for this case (question 6), so note what you think it should say:
>>>
>>> ```powershell
>>> $env:SSH_AUTH_SOCK = '\\.\pipe\sshepherd-test-nothing'
>>> ```
>>>
>>> - [ ] Confirm that `ssh` really has no agent: in the same console, Windows' `ssh-add -l` fails to connect.
>>> - [ ] Put it back:
>>>
>>> ```powershell
>>> Remove-Item Env:SSH_AUTH_SOCK
>>> ```
>>
>>> #### 1Password or Bitwarden, if you use one:
>>> their SSH agents take over the Windows agent's pipe, which only works with the Windows agent stopped and disabled. Turn their SSH agent on by their own instructions.
>>>
>>> - [ ] `sshepherd status` gives:
>>>
>>> ```text
>>> stopped (disabled)
>>> also found: 1Password at \\.\pipe\openssh-ssh-agent
>>> ssh uses: 1Password at \\.\pipe\openssh-ssh-agent
>>> warning: ssh uses 1Password, not the agent sshepherd manages
>>> next: run `sshepherd enable --elevate`
>>> ```
>>>
>>> Bitwarden shows as `Bitwarden`.
>>> - [ ] Confirm with Windows: `Get-Service ssh-agent` shows `Stopped` and `Disabled`, the pipe exists, and `Get-Process 1Password` (or `Bitwarden`) is running.
>>> - [ ] Turn their SSH agent off, then put the Windows agent back with `sshepherd enable --elevate`, `sshepherd autostart on --elevate` and `sshepherd start`.
>>
>>> #### If it fails:
>>> for each agent, note what `status` printed and what Windows showed. This is the least-tested part of sshepherd.

## Not tested here

These parts of the definitions can't be tested safely on a working machine. They need the agent uninstalled, the service broken, or your home folder hidden:
- **The agent not installed:** every command's not-installed message, and `status`'s ``not installed``.
- **`status` failing:** exit code 1 when the service manager can't be reached.
- **Stalls:** ``the SSH agent stopped making progress while starting``, or ``while stopping``.
- **Elevation failing:** ``failed to start sshepherd with administrator rights: {reason}``.
- **No home folder:** ``could not find your home folder, so give the key file's full path``, and `keys list`'s ``could not find your home folder, so no key files were looked for``.
- **Missing pieces for `keys generate`:**
  - making a missing `~/.ssh` folder, and its permissions
  - ``failed to make the folder {path}: {reason}``
  - ``{path} was not found; install the OpenSSH client first``
  - ``ssh-keygen stopped with {status}; its message above says why``
- **An unreadable `.pub` file,** as opposed to a damaged one: ``failed to read the public key file {path}: {reason}`` in `keys list`.
- **The agent refusing a lock or unlock:** these refusal messages are for agents that answer, and the Windows agent never does:
  - ``the SSH agent refused to lock; it may be locked already, or may not allow locking``
  - ``the SSH agent refused to unlock; the passphrase may be wrong, or the agent was not locked; `sshepherd keys unlock` tries again``

## Not built yet

These are defined in [PLAN.md](PLAN.md#feature-definitions), but not built on Windows. Typing the first four today gives clap's "unrecognized subcommand" error:
- **[`setup`](PLAN.md#feature-setup):** one admin prompt to enable the agent, start it at boot, and let you stop it without admin rights.
- **[`config`](PLAN.md#feature-config)** and **[`env`](PLAN.md#feature-env):** on Windows these will say there's nothing to set, because `ssh` finds the pipe by itself.
- **[`sudo-env`](PLAN.md#feature-sudo-env):** this will say it isn't needed on Windows.
- **[Bridge mode](PLAN.md#feature-bridge-mode):** letting WSL, Git Bash and Pageant users reach the Windows agent.
- **[Continuous integration](PLAN.md#feature-continuous-integration)** on a Windows runner, and **[the Windows README](PLAN.md#feature-platform-readmes).**

## Clean up

- [ ] Take the test keys out of the agent. Some will say the agent doesn't hold them, which is fine:

```powershell
"a","b","c","e","p","s" | ForEach-Object { sshepherd keys remove "$HOME\.ssh\sshepherd-test-$_" }
```

```powershell
sshepherd keys remove "$env:TEMP\sshepherd-test-r"
```

- [ ] Delete the test files:

```powershell
Remove-Item "$HOME\.ssh\sshepherd-test-*", "$env:TEMP\sshepherd-test-r*"
```

- [ ] Add back your own keys, from the list you made in [Getting ready](#getting-ready), with `sshepherd keys add <file>`.
- [ ] Take out any `IdentityAgent` line you added to `~/.ssh/config`. Stop Git Bash's agent if it's still running, with `ssh-agent -k`.
- [ ] Check that `Get-Service ssh-agent` matches what you wrote down in [Getting ready](#getting-ready).

## Results

For each failure, note the command, everything it printed (including the code location at the end of any error), and what Windows' own check showed.

| Test | Passed | What happened instead |
|---|---|---|
| [`status`](#test-status) | | |
| [Arguments, help and version](#test-arguments-help-and-version) | | |
| [`--elevate`](#test---elevate) | | |
| [`start`](#test-start) | | Known to fail: no `sshepherd config` note |
| [`stop`](#test-stop) | | |
| [`enable` and `disable`](#test-enable-and-disable) | | |
| [`autostart`](#test-autostart) | | |
| [`keys generate`](#test-keys-generate) | | |
| [`keys list`](#test-keys-list) | | |
| [`keys add`](#test-keys-add) | | Known to fail: damaged key error |
| [Keys survive a restart](#test-keys-survive-a-restart) | | |
| [`keys add-new`](#test-keys-add-new) | | |
| [`keys remove`](#test-keys-remove) | | Known to fail: damaged key error |
| [`keys lock` and `keys unlock`](#test-keys-lock-and-keys-unlock) | | |
| [Other agents: Git for Windows](#test-other-agent-detection) | | |
| [Other agents: Pageant](#test-other-agent-detection) | | |
| [Other agents: `SSH_AUTH_SOCK` pointing at nothing](#test-other-agent-detection) | | |
| [Other agents: 1Password or Bitwarden](#test-other-agent-detection) | | |
