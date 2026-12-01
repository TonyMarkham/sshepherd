# 03. Stop When Already Stopped

## Purpose

This test checks that `sshepherd stop`, when the agent is already stopped, says
so without needing administrator rights, because there is nothing to change.
It passes when the message matches, and Windows still shows the agent stopped.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [02. Stop A Running Agent](02-stop-a-running-agent.md) has passed.
- An ordinary console, for the whole test. The Procedure needs no elevated
  rights. Setup stops the agent through `--elevate` and a UAC prompt.

## Setup

### S1. Record the agent's state and startup type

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
> Cleanup you did not finish, then run S1 again.

```text expected-result
Running Automatic
```

### S2. Stop the agent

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

```text expected-result
stopped the SSH agent; its keys are kept, and come back when it starts
```

## Procedure

### 1. Stop the stopped agent, without --elevate

```powershell shell-windows
sshepherd stop
```

```text expected-result
the SSH agent is already stopped
```

### 2. Confirm with Windows that the agent is still stopped

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result
 Status StartType
 ------ ---------
Stopped Automatic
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

Go on to [04. Start A Stopped Agent](04-start-a-stopped-agent.md).
