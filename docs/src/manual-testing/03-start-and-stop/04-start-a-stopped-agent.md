# 04. Start A Stopped Agent

## Purpose

This test checks that `sshepherd start` starts a stopped agent without
administrator rights, waits until it accepts connections, and says it started,
with its pipe. It passes when the message matches, Windows' own `ssh-add` then
connects to it, and Windows shows the agent running with its pipe.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [02. Stop A Running Agent](02-stop-a-running-agent.md) has passed.
- `SSH_AUTH_SOCK` not set in this console, because the steps run Windows' own
  `ssh-add`, which reads it. Setup takes it out of this console if it is set.
- An ordinary console, for the whole test. The Procedure needs no elevated
  rights. Setup stops the agent through `--elevate` and a UAC prompt.

## Setup

### S1. Take SSH_AUTH_SOCK out of this console

The steps run Windows' own `ssh-add`, which reads `SSH_AUTH_SOCK`. This takes
it out of this console if it is set. A new console gets it back if it is set
for your account, so run the rest of this test in this console.

```powershell shell-windows
& {
    if ($env:SSH_AUTH_SOCK) { Remove-Item Env:SSH_AUTH_SOCK }
    if ($env:SSH_AUTH_SOCK) { throw "SSH_AUTH_SOCK is still set to $env:SSH_AUTH_SOCK" }
    'SSH_AUTH_SOCK is not set'
}
```

```text expected-result
SSH_AUTH_SOCK is not set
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

```text expected-result __reconstructed__
Running Automatic
```

### S3. Stop the agent

Stop the agent, so the test starts from a stopped agent.

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` can't use your keys until Cleanup
> starts the agent again.

> [!CAUTION]
>
> Stopping the service needs administrator rights. `--elevate` shows a UAC
> prompt: approve it. If you decline it, or press No, sshepherd prints
> `the administrator prompt was declined`, with a code location in square
> brackets, and the agent keeps running: do not go on with this test, and run
> Cleanup.

```powershell shell-windows
sshepherd stop --elevate
```

```text expected-result __reconstructed__
stopped the SSH agent; its keys are kept, and come back when it starts
```

## Procedure

### 1. Start the agent

Starting the service needs no administrator rights on Windows, so this has no
`--elevate`.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### 2. Check the agent accepts connections

Connect to the agent with Windows' own `ssh-add`, which lists the keys it
holds. This shows that the agent `start` said it had started accepts
connections.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or `The agent has no identities.`
> There is no `Error connecting to agent` message.

### 3. Confirm with Windows that the agent is running

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> Starting the agent did not change how it starts.

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running Automatic
```

### 4. Confirm with Windows that the pipe is back

```powershell shell-windows
Test-Path \\.\pipe\openssh-ssh-agent
```

```text expected-result __reconstructed__
True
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

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running Automatic
```

### C3. Next

Go on to [05. Start Warns When ssh Uses Another Agent](05-start-warns-when-ssh-uses-another-agent.md).
