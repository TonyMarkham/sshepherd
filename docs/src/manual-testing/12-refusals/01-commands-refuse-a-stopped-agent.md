# 01. Commands Refuse A Stopped Agent

## Purpose

This test checks that every key command that needs a running agent checks it
first, and refuses a stopped agent before doing anything else, with the error
that names `sshepherd start`. It passes when `keys add`, `keys remove --all`,
`keys lock`, `keys unlock` and `keys add-new` each print that error, ask for
nothing and make nothing. `keys list`, which still lists with a
stopped agent, is checked in
[04. List Keys With A Stopped Agent](../06-list-keys/04-list-keys-with-a-stopped-agent.md).

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) has passed.
- `SSH_AUTH_SOCK` not set in this console, because Cleanup runs Windows' own
  `ssh-add`, which reads it.
- An ordinary console for the Procedure and Cleanup, which need no elevated
  rights. Setup stops the agent through `--elevate` and a UAC prompt.

## Setup

### S1. Check no sshepherd-test-d key is there

Check that no key named `sshepherd-test-d` is in your `.ssh` folder, so that
step 6 can show `keys add-new` made nothing. This stops with an error if one is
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
still there, or if the agent is not running with startup type Automatic, as
[Before You Start](../README.md#before-you-start) needs.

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

### S3. Stop the agent

Stop the agent, so the test starts from a stopped agent.

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` can't use your keys until Cleanup
> puts the agent back.

> [!CAUTION]
>
> Stopping the service needs administrator rights. `--elevate` shows a UAC
> prompt: approve it. If you decline it, sshepherd prints
> `the administrator prompt was declined` and stops nothing: run the command
> again, and approve the prompt.

```powershell shell-windows
sshepherd stop --elevate
```

```text expected-result __reconstructed__
stopped the SSH agent; its keys are kept, and come back when it starts
```

## Procedure

### 1. Add the standard keys

```powershell shell-windows
sshepherd keys add
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code.
> `ssh-add` does not run, and nothing asks for a passphrase.

```text expected-result __reconstructed__
the SSH agent is stopped; run `sshepherd start` first
```

### 2. Remove every key

```powershell shell-windows
sshepherd keys remove --all
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code.

```text expected-result __reconstructed__
the SSH agent is stopped; run `sshepherd start` first
```

### 3. Lock the agent

```powershell shell-windows
sshepherd keys lock
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code. No
> passphrase prompt appears before the error.

```text expected-result __reconstructed__
the SSH agent is stopped; run `sshepherd start` first
```

### 4. Unlock the agent

```powershell shell-windows
sshepherd keys unlock
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code. No
> passphrase prompt appears before the error.

```text expected-result __reconstructed__
the SSH agent is stopped; run `sshepherd start` first
```

### 5. Make and add a new key

```powershell shell-windows
sshepherd keys add-new sshepherd-test-d
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code.
> `ssh-keygen` does not run, and nothing asks for a passphrase.

```text expected-result __reconstructed__
the SSH agent is stopped; run `sshepherd start` first
```

### 6. Check that add-new made nothing

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-d", "$HOME\.ssh\sshepherd-test-d.pub"
```

```text expected-result __reconstructed__
False
False
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Start the agent and delete the record

Start the agent if it is not running, then delete the record Setup made. This
needs no administrator rights, because the test never changes the startup type,
so it runs in the ordinary test console. If there is no record, this changes
nothing and says so.

This stops, deleting nothing, if the startup type is not Automatic: then the
record belongs to another test that changed it. Leave the record, run the
Cleanup of the last test you ran whose Cleanup you did not finish, then run
this block again.

```powershell shell-windows
& {
    $ErrorActionPreference = 'Stop'
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so there is nothing to put back"; return }
    if ("$((Get-Service ssh-agent).StartType)" -ne 'Automatic') { throw "the startup type is not Automatic, so $record is another test's: leave it, and run the Cleanup of the last test whose Cleanup you did not finish" }
    if ((Get-Service ssh-agent).Status -ne 'Running') { Start-Service ssh-agent }
    Remove-Item $record
}
```

> [!EXPECTED]
>
> Nothing is printed, unless there is no record, when a `WARNING:` line says
> so; or the agent takes a moment to start, when PowerShell prints a
> `WARNING: Waiting for service …` line; or the startup type is not
> Automatic, when it stops with the error described before it.

### C2. Confirm the agent is back as it was

Then confirm the agent is back as it was.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running Automatic
```

### C3. Remove any sshepherd-test-d key

Then, if `keys add-new` made a `sshepherd-test-d` key despite the error, take
it out of the agent, then delete its files. Setup checked that none was there
before the test. Files named `sshepherd-test-…` are only ever made by these
tests. If the agent does not hold the key, `ssh-add` says it could not remove
it, which is fine.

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

Go on to [02. Commands Refuse A Disabled Agent](02-commands-refuse-a-disabled-agent.md).
