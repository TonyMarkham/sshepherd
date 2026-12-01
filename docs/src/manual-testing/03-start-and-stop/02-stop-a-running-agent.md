# 02. Stop A Running Agent

## Purpose

This test checks that `sshepherd stop --elevate` stops a running agent, waits
until it has stopped, and says that on Windows its keys are kept for when it
starts again. It passes when `stop` prints that, and both `sshepherd status`
and Windows show the agent stopped with its startup type unchanged.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [01. Report A Running Agent](../01-status/01-report-a-running-agent.md) has passed.
- No other SSH agent running: no Git for Windows `ssh-agent`, Pageant,
  1Password or Bitwarden SSH agent.
- No `IdentityAgent` line in `~/.ssh/config`. Setup checks this, and takes
  `SSH_AUTH_SOCK` out of this console if it is set.
- An ordinary console, for the whole test. Step 1 needs administrator rights,
  which it gets through `--elevate` and a UAC prompt.

## Setup

### S1. Take SSH_AUTH_SOCK out and check for IdentityAgent

Step 2 expects no `ssh uses:` line, which holds only while `ssh` looks at the
Windows pipe: it does when neither its `IdentityAgent` setting nor
`SSH_AUTH_SOCK` is set. This takes `SSH_AUTH_SOCK` out of this console if it is
set, then checks that `ssh` has no `IdentityAgent` setting, using Windows' own
`ssh`, which is the one sshepherd asks. A new console gets `SSH_AUTH_SOCK` back
if it is set for your account, so run the rest of this test in this console.
This stops with an error if `ssh` has an `IdentityAgent` setting.

```powershell shell-windows
& {
    if ($env:SSH_AUTH_SOCK) { Remove-Item Env:SSH_AUTH_SOCK }
    if ($env:SSH_AUTH_SOCK) { throw "SSH_AUTH_SOCK is still set to $env:SSH_AUTH_SOCK" }
    $identityAgent = (& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid) -match '^identityagent '
    if ($identityAgent) { throw "ssh has the setting '$identityAgent'; this test needs no IdentityAgent setting" }
    'SSH_AUTH_SOCK is not set, and ssh has no IdentityAgent setting'
}
```

> [!WARNING]
>
> If the check stopped because of an `IdentityAgent` setting, do not go on: this
> test needs no `IdentityAgent` line in `~/.ssh/config`.

```text expected-result
SSH_AUTH_SOCK is not set, and ssh has no IdentityAgent setting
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
> Cleanup you did not finish, then run S2 again.

```text expected-result
Running Automatic
```

## Procedure

### 1. Stop the agent

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` cannot use your keys until it
> starts again. Cleanup starts it.

> [!CAUTION]
>
> Stopping the service needs administrator rights. `--elevate` shows a UAC
> prompt: approve it. If you decline it, or press No, sshepherd prints
> `the administrator prompt was declined`, with a code location in square
> brackets, and the agent keeps running: stop the test there, and run Cleanup.

```powershell shell-windows
sshepherd stop --elevate
```

> [!NOTE]
>
> The line below appears in this console, not in a new window.

```text expected-result
stopped the SSH agent; its keys are kept, and come back when it starts
```

### 2. Check what status reports

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> There is no `ssh uses:` line, because nothing answers on the pipe while the
> agent is stopped. The definition of `status` in PLAN.md gives no wording for
> `ssh` having no agent, so this box follows the code.

```text expected-result
stopped (automatic)
next: run `sshepherd start`
```

### 3. Confirm with Windows that the agent is stopped

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> Stopping the agent did not change how it starts.

```text expected-result

 Status StartType
 ------ ---------
Stopped Automatic

```

### 4. Confirm with Windows that the pipe is gone

```powershell shell-windows
Test-Path \\.\pipe\openssh-ssh-agent
```

```text expected-result
False
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Start the agent and delete the record

In this test console, start the agent if it is not running, then delete the
record. The test never changes the startup type, so this needs no
administrator rights. If there is no record, this changes nothing and says so.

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

Confirm the agent is back as it was.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result

 Status StartType
 ------ ---------
Running Automatic

```

### C3. Next

Go on to [03. Stop When Already Stopped](03-stop-when-already-stopped.md).
