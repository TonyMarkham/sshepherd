# Manual Testing

## Purpose

These tests check sshepherd's commands by hand on a real Windows machine,
against what each command is meant to do: the
[feature definitions in PLAN.md](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-definitions),
with the Windows wording from
[PLAN_win.md](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN_win.md#features).
Where sshepherd does not yet do what a definition says, the page says so in a
red Caution at the very top, before you run anything: either the whole test is
**not testable yet** and you skip it, or one step **can't pass yet** and the
Caution says what to do about that step.

They are done by hand because each one changes the machine: they start, stop,
enable and disable the Windows `ssh-agent` service, change whether it starts at
boot, add and remove the keys it holds, write key files in your `.ssh` folder,
and show UAC prompts that only a person can answer.

## Platforms

Windows.

## Before You Start

Every test needs:

- A Windows machine with the OpenSSH Client optional feature, which provides
  the `ssh-agent` service and `C:\Windows\System32\OpenSSH\ssh-add.exe` and
  `ssh-keygen.exe`.
- PowerShell 7.3 or later, the `pwsh` console. Windows PowerShell 5.1 and
  PowerShell before 7.3 drop empty arguments such as `-N ''`, which several
  tests pass to `ssh-keygen`.
- An account in the Administrators group, so you can approve UAC prompts
  yourself. An elevated copy started with another account's credentials runs
  as that account, with a different `.ssh` folder and temporary folder, and
  the tests do not cover that.
- Steps B1 to B7 below done: the build, the `sshepherd` alias in the console
  you run the tests in, the agent running and starting at boot, and nothing
  left from an earlier run.

These tests change the machine's state. They stop and start the agent, so
`ssh` and `git` cannot use your keys while it is stopped. They change its
startup type and put it back. They add and remove keys in the agent, and
[08. Remove Every Key](10-remove-keys/08-remove-every-key.md) and
[09. Remove Every Key From An Empty Agent](10-remove-keys/09-remove-every-key-from-an-empty-agent.md)
remove your own keys as well as the test keys, then ask you to add yours back. They write files named
`sshepherd-test-…` in your `.ssh` folder and your temporary folder. Each
test's Setup records what it changes, and its Cleanup, the last section of
the page, puts it back. If a step fails, note it and go on to the next step:
the steps after it still count. If you stop part way, go straight to Cleanup
and run it. A test that changes nothing, and leaves nothing open, says in its
Cleanup that there is nothing to restore.

Some Setup commands check first and stop with an error, changing nothing, when
something is left from an earlier test or the machine is not in the state the
test needs. If one does, stop that test there: do not run the rest of its
Setup, or any step of its Procedure. If its Setup made anything before it
stopped, run its Cleanup now. The error says what is wrong, and the warning
right after the command says what to do. Usually that is to run the Cleanup of
the last test you ran whose Cleanup you did not finish. Then start this test's
Setup again.

Error messages end with a place in sshepherd's code in square brackets, such as
`[crates\cli\src\commands\keys_command.rs:182:24]`. The file, line and column
change as the code changes, so an expected result leaves the bracket out, and
the note above it says so. Check that an error ends with exactly one such
bracket unless the step says otherwise, and include it in any report.

Some expected results have a red dashed border that marches around them, and
a header saying they are reconstructed from the source, not captured from a
run. Their output was worked out from sshepherd's code, and only a real run
shows whether it is right. When you run a step with such a result:

- If the step did what it should, capture its output. Replace the block's
  contents with exactly what the run printed, and remove `__reconstructed__`
  from the block's fence in the same edit. Or report the output to Claude,
  who makes the edit. Never remove `__reconstructed__` alone: that would make
  the output look captured when it is not.
- If the step failed, report the failure and leave the block as it is.

Standard output and standard error both show in the console. To tell them
apart, run the command again with `2>$null` on the end: whatever disappears
was on standard error.

Run these steps in order before the first test, in an ordinary PowerShell 7
console, not one opened with **Run as administrator**. This is the console you
run the tests in.

### B1. Build the version under test

Change to the root of the sshepherd repository, and build it.

```powershell shell-windows
cargo build --release
```

> [!EXPECTED]
>
> Cargo prints its progress, ending with a `Finished` line. There is no
> `error:` line.

### B2. Let this console run the build as sshepherd

Still at the root of the repository, let this console run the build from B1 as
plain `sshepherd`. This lasts until you close the console, so in every new
console a test opens, change to the root of the repository and do this again.

```powershell shell-windows
Set-Alias sshepherd (Resolve-Path .\target\release\sshepherd.exe)
```

> [!EXPECTED]
>
> Nothing is printed.

### B3. Check that the agent is running and starts at boot

Check with Windows. Every test starts from this state, and every test that
changes it puts it back in its Cleanup.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> Windows installs the agent Disabled, so on a machine that has never used it,
> this shows something else.

```text expected-result
 Status StartType
 ------ ---------
Running Automatic
```

### B4. Make the agent start at boot, and start it

Only if B3 showed anything other than `Running Automatic`, make the agent start
at boot, then start it.

> [!CAUTION]
>
> This does not work in an ordinary console: the service commands fail, such
> as `Set-Service` with `Access is denied`, and nothing changes. Open a
> PowerShell 7 console with **Run as administrator**, and run this there.
> Opening it shows a UAC prompt: approve it. If you decline it, nothing
> changes, so the tests can't start until you have run this in a console
> opened with **Run as administrator**. It does not use `sshepherd`, so that
> console needs no alias.

```powershell shell-windows
Set-Service ssh-agent -StartupType Automatic; Start-Service ssh-agent
```

> [!EXPECTED]
>
> Nothing is printed, unless the agent takes a moment to start: then
> PowerShell prints a `WARNING: Waiting for service …` line.

Then close the administrator console, and run B3 again in your test console.
Do not start the tests until it shows `Running Automatic`.

### B5. Check the agent holds no test key

A test whose Cleanup did not finish, in this session or an earlier one, can
leave its test key in the agent, and a later test's Setup then stops. Every
test key's comment starts `sshepherd test`. List any the agent holds.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l | Select-String 'sshepherd test'
```

> [!WARNING]
>
> If it lists any key, take each one out of the agent with B6, then run B5
> again.

> [!EXPECTED]
>
> Nothing is printed.

### B6. Only if B5 listed a key: take it out of the agent

> [!WARNING]
>
> **Run this step only if B5 listed a key.** If B5 printed nothing, skip this
> step and go straight to B7.

Take each key B5 listed out of the agent by its fingerprint: the text starting
`SHA256:` on its line. Run this once for each key, putting that key's
fingerprint in place of the one below. The key's files are not needed, and are
not touched.

```powershell shell-windows
sshepherd keys remove SHA256:Lm7Qa2Zx9VbN4cT1wKe8RhY3uJ6fD0sPgOiE5nBtWqM
```

> [!NOTE]
>
> The fingerprint, comment and type of the key you removed show in place of
> the ones below.

```text expected-result __reconstructed__
removed SHA256:Lm7Qa2Zx9VbN4cT1wKe8RhY3uJ6fD0sPgOiE5nBtWqM sshepherd test n (ssh-ed25519); it won't come back when the agent restarts
```

Then run B5 again. Do not go on until it prints nothing.

### B7. Clear test files left from an earlier run

A test whose Cleanup did not finish also leaves `sshepherd-test-…` files in
your temporary folder or your `.ssh` folder, and a later test's Setup stops
when it finds one. This step finds them and tells you, for each one, what it
did or what you need to do.

It deletes the files that are safe to delete: the record of the agent's state,
because B3 and B4 have already put the agent back, and test keys, because B5
and B6 have already taken them out of the agent. It leaves any file that holds
something of yours, such as your keys or your `~/.ssh/config`, and names the
test whose Cleanup puts it back.

> [!CAUTION]
>
> This deletes files named `sshepherd-test-…`. Only these tests make files
> with that name, and it never deletes one that holds your keys or your
> `~/.ssh/config`.

```powershell shell-windows
& {
    $found = @(Get-ChildItem "$env:TEMP\sshepherd-test-*", "$HOME\.ssh\sshepherd-test-*", "$HOME\.ssh\config.sshepherd-test-backup" -Force -ErrorAction SilentlyContinue)
    if ($found.Count -eq 0) { 'nothing is left from an earlier run'; return }
    $keyFiles = Test-Path "$env:TEMP\sshepherd-test-agent-key-files.txt"
    foreach ($file in $found) {
        $cleanup = switch ($file.Name) {
            { $_ -in 'sshepherd-test-agent-keys.txt', 'sshepherd-test-agent-key-files.txt' } { if ($keyFiles) { 'the chapter 10. Remove Keys, open the page 08. Remove Every Key' } else { 'the chapter 06. List Keys, open the page 03. Note An Agent With No Keys' } }
            'sshepherd-test-standard-keys.txt' { 'the chapter 08. Add Keys, open the page 09. Add The Standard Key Files' }
            'sshepherd-test-home' { 'the chapter 08. Add Keys, open the page 10. Refuse When There Are No Standard Key Files' }
            'sshepherd-test-find-pageant.txt' { 'the chapter 14. Other Agents, open the page 03. Find Pageant' }
            { $_ -in 'sshepherd-test-pageant.txt', 'sshepherd-test-pageant.conf', 'config.sshepherd-test-backup' } { 'the chapter 14. Other Agents, open the page 04. Pageant In Use' }
        }
        if ($cleanup) { "kept $($file.FullName): in $cleanup and run its Cleanup" }
        else { Remove-Item $file.FullName; "deleted $($file.FullName)" }
    }
}
```

> [!WARNING]
>
> If it printed a `kept` line, that file holds something of yours that only
> one page's Cleanup puts back. In the chapter the line names, open the page it
> names, run that page's Cleanup, then run B7 again. The pages it can name are:
>
> - In the chapter 06. List Keys, the page
>   [03. Note An Agent With No Keys](06-list-keys/03-note-an-agent-with-no-keys.md).
> - In the chapter 08. Add Keys, the pages
>   [09. Add The Standard Key Files](08-add-keys/09-add-the-standard-key-files.md)
>   and
>   [10. Refuse When There Are No Standard Key Files](08-add-keys/10-refuse-when-there-are-no-standard-key-files.md).
> - In the chapter 10. Remove Keys, the page
>   [08. Remove Every Key](10-remove-keys/08-remove-every-key.md).
> - In the chapter 14. Other Agents, the pages
>   [03. Find Pageant](14-other-agents/03-find-pageant.md) and
>   [04. Pageant In Use](14-other-agents/04-pageant-in-use.md).
>
> If it printed only `deleted` lines, run B7 again. Do not start the tests
> until it prints `nothing is left from an earlier run`.

If nothing was left from an earlier run:

```text expected-result __reconstructed__
nothing is left from an earlier run
```

> [!NOTE]
>
> It prints one `deleted` line for each leftover it deleted, with your own
> path in place of the one below.

If it deleted leftovers:

```text expected-result
deleted C:\Users\tony\AppData\Local\Temp\sshepherd-test-agent.txt
```

> [!NOTE]
>
> It prints one `kept` line for each file that holds something of yours, with
> your own path, and the chapter and page for that file, in place of the ones
> below. `deleted` lines for other leftovers can come among them.

If it kept a file that holds something of yours:

```text expected-result __reconstructed__
kept C:\Users\tester\AppData\Local\Temp\sshepherd-test-standard-keys.txt: in the chapter 08. Add Keys, open the page 09. Add The Standard Key Files and run its Cleanup
```

### B8. Next

Go on to [01. Status](01-status/README.md).

## Features

| Feature | What its tests cover | Platforms |
| --- | --- | --- |
| [01. Status](01-status/README.md) | Reporting a running agent's state, startup type and pipe, and the agent `ssh` uses. | All |
| [02. Command Line](02-command-line/README.md) | Help, version, and the message for a wrong argument. | All |
| [03. Start And Stop](03-start-and-stop/README.md) | Starting and stopping the agent, and saying so when there is nothing to do. | All |
| [04. Enable And Disable](04-enable-and-disable/README.md) | Letting the agent start or stopping it from starting, and the disabled report. | All |
| [05. Autostart](05-autostart/README.md) | Choosing whether the agent starts by itself at boot. | All |
| [06. List Keys](06-list-keys/README.md) | Listing key files and the keys the agent holds with `keys list`. | All |
| [07. Generate Keys](07-generate-keys/README.md) | Making new key pairs with `keys generate`, and the names it refuses. | All |
| [08. Add Keys](08-add-keys/README.md) | Adding keys to the agent with `keys add`, and keeping them across a restart. | All |
| [09. Add A New Key](09-add-new-key/README.md) | Making a key and adding it in one step with `keys add-new`. | All |
| [10. Remove Keys](10-remove-keys/README.md) | Taking keys out of the agent with `keys remove`. | All |
| [11. Lock And Unlock](11-lock-and-unlock/README.md) | Locking and unlocking the agent, which the Windows agent does not support. | All |
| [12. Refusals](12-refusals/README.md) | Every command that needs a usable agent refusing a stopped or disabled one before doing anything. | All |
| [13. Elevation](13-elevation/README.md) | Running one command with administrator rights through `--elevate`. | All |
| [14. Other Agents](14-other-agents/README.md) | Finding other SSH agents, and warning when `ssh` uses one of them. | All |

## Order

Test the features in this order, the order of the table. Every test runs after
the tests of every command it uses.

### 1. Status

[01. Status](01-status/README.md) comes first, because almost every later test reads
`sshepherd status` to see the agent's state.

### 2. Command Line

[02. Command Line](02-command-line/README.md) comes next. It checks only argument
handling, and needs nothing else.

### 3. Start And Stop

[03. Start And Stop](03-start-and-stop/README.md) changes the service. It comes before
the key features, which need the agent running, and before the tests that stop
the agent in their Setup. `stop` needs administrator rights through
`--elevate`, and `start` does not; an approved prompt doing its job is all it
needs of `--elevate`, which
[02. Stop A Running Agent](03-start-and-stop/02-stop-a-running-agent.md) shows first.

### 4. Enable And Disable

[04. Enable And Disable](04-enable-and-disable/README.md) changes the service too. It
comes before the key features, which need the agent enabled, and before the
tests that disable the agent in their Setup. `enable` and `disable` need
administrator rights through `--elevate`, which Start And Stop has already
shown doing its job.

### 5. Autostart

[05. Autostart](05-autostart/README.md) changes whether the agent starts at boot, and
comes before the key features. `autostart` needs administrator rights through
`--elevate`, like `enable` and `disable`.

### 6. List Keys

[06. List Keys](06-list-keys/README.md) comes first of the key features, because the
others check their results with `sshepherd keys list`. Its tests make their
keys with Windows' own `ssh-keygen`, so it needs no other key feature.

### 7. Generate Keys

[07. Generate Keys](07-generate-keys/README.md) follows List Keys, after the features
whose commands it uses.

### 8. Add Keys

[08. Add Keys](08-add-keys/README.md) follows Generate Keys, after the features whose
commands it uses.

### 9. Add A New Key

[09. Add A New Key](09-add-new-key/README.md) follows Add Keys, after the features
whose commands it uses.

### 10. Remove Keys

[10. Remove Keys](10-remove-keys/README.md) follows Add A New Key, after the features
whose commands it uses.

### 11. Lock And Unlock

[11. Lock And Unlock](11-lock-and-unlock/README.md) follows Remove Keys, after the
features whose commands it uses.

### 12. Refusals

[12. Refusals](12-refusals/README.md) checks that every command needing a usable
agent refuses a stopped or disabled one. It comes after every feature whose
commands it runs: `start`, `autostart` and every `keys` command that needs the
agent.

### 13. Elevation

[13. Elevation](13-elevation/README.md) checks the rest of `--elevate`: refusing
without it, a declined prompt, the console, and the keys an
elevated copy sees. It comes after the key features, because one of its tests
uses `keys list`.

### 14. Other Agents

[14. Other Agents](14-other-agents/README.md) comes last, and its tests are optional:
run only those for programs you have.
