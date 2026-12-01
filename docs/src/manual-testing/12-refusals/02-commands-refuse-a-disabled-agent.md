# 02. Commands Refuse A Disabled Agent

## Purpose

This test checks that a stopped, disabled agent is refused by every command
that needs a usable agent, with the error that names
`sshepherd enable --elevate`. It passes when `start`, `autostart on`,
`keys add`, `keys remove --all`, `keys lock`, `keys unlock` and `keys add-new`
each print that error, ask for nothing and make nothing, and Windows still
shows the agent stopped and disabled. What `status` reports for
this agent is checked in
[02. Report A Disabled Agent](../04-enable-and-disable/02-report-a-disabled-agent.md), and
`keys list`, which still lists, in
[05. List Keys With A Disabled Agent](../06-list-keys/05-list-keys-with-a-disabled-agent.md).

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) has passed.
- [01. Disable A Running Agent](../04-enable-and-disable/01-disable-a-running-agent.md) has passed.
- `SSH_AUTH_SOCK` not set in this console, because Cleanup runs Windows' own
  `ssh-add`, which reads it.
- An ordinary console for Setup and the Procedure, which need no elevated
  rights of their own. Setup disables and stops the agent through `--elevate`
  and two UAC prompts. Part of Cleanup needs a console opened with
  **Run as administrator**, as Cleanup says.

## Setup

### S1. Check no sshepherd-test-d key is there

Check that no key named `sshepherd-test-d` is in your `.ssh` folder, so that
step 8 can show `keys add-new` made nothing. This stops with an error if one is
there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-d"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    'no sshepherd-test-d files'
}
```

> [!WARNING]
>
> If it stopped, run the Cleanup of the last test you ran whose Cleanup you did
> not finish, then start this Setup again.

```text expected-result __reconstructed__
no sshepherd-test-d files
```

### S2. Record the agent's state and startup type

Record the agent's state and startup type, so Cleanup can put them back. This
stops with an error, and records nothing, if a record from an earlier test is
still there. It also stops, recording nothing, if the agent is not running with
startup type Automatic, as [Before You Start](../README.md#before-you-start)
needs.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run that test's Cleanup first" }
    $service = Get-Service ssh-agent
    if ("$($service.Status) $($service.StartType)" -ne 'Running Automatic') { throw "the agent is $($service.Status) $($service.StartType), not Running Automatic as Before You Start needs; run the Cleanup of the last test whose Cleanup you did not finish" }
    "$($service.Status) $($service.StartType)" | Set-Content $record
    Get-Content $record
}
```

> [!WARNING]
>
> If it stopped, do not go on: run the Cleanup of the last test you ran whose
> Cleanup you did not finish, then start this Setup again.

```text expected-result __reconstructed__
Running Automatic
```

### S3. Disable the agent, then stop it

Disable the agent, then stop it, so the test starts from a stopped, disabled
agent.

> [!CAUTION]
>
> This disables and stops the agent, so `ssh` and `git` can't use your keys
> until Cleanup puts the agent back.

> [!CAUTION]
>
> Disabling and stopping the service need administrator rights. Each
> `--elevate` shows a UAC prompt: approve both. If you decline one, sshepherd
> prints `the administrator prompt was declined` and changes nothing: run that
> command again, and approve the prompt.

```powershell shell-windows
sshepherd disable --elevate
```

```text expected-result __reconstructed__
disabled the SSH agent; it keeps running until `sshepherd stop` stops it
```

```powershell shell-windows
sshepherd stop --elevate
```

```text expected-result __reconstructed__
stopped the SSH agent; its keys are kept, and come back when it starts
```

## Procedure

### 1. Start the agent

```powershell shell-windows
sshepherd start
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code.

```text expected-result __reconstructed__
the SSH agent is disabled; run `sshepherd enable --elevate` first
```

### 2. Turn autostart on

```powershell shell-windows
sshepherd autostart on
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code.

```text expected-result __reconstructed__
the SSH agent is disabled; run `sshepherd enable --elevate` first
```

### 3. Add the standard keys

```powershell shell-windows
sshepherd keys add
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code.
> `ssh-add` does not run, and nothing asks for a passphrase.

```text expected-result __reconstructed__
the SSH agent is disabled; run `sshepherd enable --elevate` first
```

### 4. Remove every key

```powershell shell-windows
sshepherd keys remove --all
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code.

```text expected-result __reconstructed__
the SSH agent is disabled; run `sshepherd enable --elevate` first
```

### 5. Lock the agent

```powershell shell-windows
sshepherd keys lock
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code. No
> passphrase prompt appears before the error.

```text expected-result __reconstructed__
the SSH agent is disabled; run `sshepherd enable --elevate` first
```

### 6. Unlock the agent

```powershell shell-windows
sshepherd keys unlock
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code. No
> passphrase prompt appears before the error.

```text expected-result __reconstructed__
the SSH agent is disabled; run `sshepherd enable --elevate` first
```

### 7. Make and add a new key

```powershell shell-windows
sshepherd keys add-new sshepherd-test-d
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code.
> `ssh-keygen` does not run, and nothing asks for a passphrase.

```text expected-result __reconstructed__
the SSH agent is disabled; run `sshepherd enable --elevate` first
```

### 8. Check that add-new made nothing

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-d", "$HOME\.ssh\sshepherd-test-d.pub"
```

```text expected-result __reconstructed__
False
False
```

### 9. Confirm with Windows that nothing was started or enabled

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Stopped  Disabled
```

This is the state Setup left.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Put back the state and startup type

Put back the state and startup type Setup recorded, then delete the record. If
there is no record, this changes nothing and says so.

> [!CAUTION]
>
> This does not work in an ordinary console: the service commands fail, such
> as `Set-Service` with `Access is denied`, and nothing is put back. Open a
> PowerShell 7 console with **Run as administrator**, and run this there.
> Opening it shows a UAC prompt: approve it. If you decline it, nothing is put
> back, so do not run any other test until you have run this in a console
> opened with **Run as administrator**. It does not use `sshepherd`, so that
> console needs no alias.

```powershell shell-windows
& {
    $ErrorActionPreference = 'Stop'
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so there is nothing to put back"; return }
    $status, $startType = (Get-Content $record) -split ' '
    if ($status -eq 'Running') {
        Set-Service ssh-agent -StartupType Manual
        Start-Service ssh-agent
    } else {
        Stop-Service ssh-agent
    }
    Set-Service ssh-agent -StartupType $startType
    Remove-Item $record
}
```

> [!EXPECTED]
>
> Nothing is printed, unless there is no record, when a `WARNING:` line says
> so, or the agent takes a moment to start or stop, when PowerShell prints a
> `WARNING: Waiting for service …` line.

### C2. Confirm the agent is back as it was

Then confirm the agent is back as it was.

> [!CAUTION]
>
> Run this in the same **Run as administrator** console as C1.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running Automatic
```

### C3. Remove any sshepherd-test-d key

Close the administrator console. Back in the ordinary test console, if
`keys add-new` made a `sshepherd-test-d` key despite the error, take it out of
the agent, then delete its files. Setup checked that none was there before the
test. Files named `sshepherd-test-…` are only ever made by these tests. If the
agent does not hold the key, `ssh-add` says it could not remove it, which is
fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
block stops with a message that says the agent is not running, and deletes
nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-d"
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    if (Test-Path "$key.pub") {
        if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the test key can't be removed from it; run ``sshepherd start``, then this block again" }
        & "$openssh\ssh-add.exe" -d "$key.pub"
        $fingerprint = (& "$openssh\ssh-keygen.exe" -lf "$key.pub").Split(' ')[1]
        if ((& "$openssh\ssh-add.exe" -l) -match [regex]::Escape($fingerprint)) { throw "the agent still holds $fingerprint, so the key files were kept" }
    }
    Remove-Item $key, "$key.pub" -ErrorAction SilentlyContinue
}
```

> [!EXPECTED]
>
> When there is no test key, which is what a pass leaves, this prints nothing.
> When there is one and the block does not stop, the only line it prints is
> `ssh-add` saying it removed the key, or that it could not.

### C4. Start the agent if C3 stopped

Only if C3 stopped with the message that the agent is not running, run this,
then run C3 again:

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C5. Confirm no test key is left

Then confirm that no test key is left.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-d", "$HOME\.ssh\sshepherd-test-d.pub"
```

```text expected-result __reconstructed__
False
False
```

### C6. Next

Go on to [13. Elevation](../13-elevation/README.md).
