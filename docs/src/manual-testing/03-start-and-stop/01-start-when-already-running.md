# 01. Start When Already Running

## Purpose

This test checks that `sshepherd start`, when the agent is already running,
says so with the pipe it serves, and changes nothing. It passes when the
message matches, and Windows still shows the agent running, with its startup
type unchanged.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [01. Report A Running Agent](../01-status/01-report-a-running-agent.md) has passed.
- An ordinary console. No elevated rights are needed.

## Setup

The agent is already running, and `start` without `--elevate` cannot change how
it starts, so this test changes nothing and there is nothing to record.

### S1. Check the agent is running and starts at boot

Check that the agent is running and starts at boot, as
[Before You Start](../README.md#before-you-start) requires, so step 3 can show
that `start` changed nothing. This changes nothing, and stops with an error if
the agent is in any other state.

```powershell shell-windows
& {
    $service = Get-Service ssh-agent
    if ($service.Status -ne 'Running' -or "$($service.StartType)" -ne 'Automatic') { throw "the agent is $($service.Status) $($service.StartType); this test needs it Running Automatic" }
    "$($service.Status) $($service.StartType)"
}
```

> [!WARNING]
>
> If it stopped, do not go on: run the Cleanup of the last test you ran whose
> Cleanup you did not finish, then run S1 again.

```text expected-result
Running Automatic
```

## Procedure

### 1. Start the running agent

```powershell shell-windows
sshepherd start
```

```text expected-result
the SSH agent is already running at \\.\pipe\openssh-ssh-agent
```

### 2. Check the line is on standard output

```powershell shell-windows
sshepherd start 2>$null
```

> [!NOTE]
>
> The line below still shows, because it is a result, which goes to standard
> output.

```text expected-result
the SSH agent is already running at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm with Windows that nothing changed

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> The output below is the state Setup checked, so `start` changed nothing.

```text expected-result

 Status StartType
 ------ ---------
Running Automatic

```

## Cleanup

### C1. Nothing to restore

Setup recorded nothing, so there is nothing to restore.

### C2. Next

Go on to [02. Stop A Running Agent](02-stop-a-running-agent.md).
