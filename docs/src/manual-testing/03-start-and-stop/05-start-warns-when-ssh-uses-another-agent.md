# 05. Start Warns When ssh Uses Another Agent

> [!CAUTION]
>
> **Not testable yet.** PLAN.md's definition of `start` requires a `note:` line
> naming `sshepherd config` when `ssh` won't find the agent, but `start` prints
> no such line today, and on Windows the `config` command is not built yet.
> Skip this test: go on to [04. Enable And Disable](../04-enable-and-disable/README.md).

## Purpose

This test checks that `sshepherd start`, after starting the agent, says how to
fix it when `ssh` won't find that agent because `SSH_AUTH_SOCK` points
somewhere else. It passes when `start` prints the started line, then the note
naming `sshepherd config`.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [02. Stop A Running Agent](02-stop-a-running-agent.md) has passed.
- `SSH_AUTH_SOCK` not set in this console: Setup takes it out if it is set,
  and Cleanup removes the value the test sets.
- No `IdentityAgent` line in `~/.ssh/config`, because `ssh` takes that setting
  before `SSH_AUTH_SOCK`, so the test would not point `ssh` elsewhere. Setup
  checks this.
- An ordinary console, for the whole test. The Procedure needs no elevated
  rights. Setup stops the agent through `--elevate` and a UAC prompt.

## Setup

### S1. Take SSH_AUTH_SOCK out and check for IdentityAgent

This takes `SSH_AUTH_SOCK` out of this console if it is set, so Cleanup can
simply remove the value the test sets, then checks that `ssh` has no
`IdentityAgent` setting, using Windows' own `ssh`. A new console gets
`SSH_AUTH_SOCK` back if it is set for your account, so run the rest of this
test in this console. This stops with an error if `ssh` has an `IdentityAgent`
setting.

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

```text expected-result __reconstructed__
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

```text expected-result __reconstructed__
Running Automatic
```

### S3. Stop the agent

Stop the agent, so `start` has an agent to start.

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

### 1. Point ssh in this console at another agent

Nothing serves this pipe, so `ssh` in this console will not find the Windows
agent.

```powershell shell-windows
$env:SSH_AUTH_SOCK = '\\.\pipe\sshepherd-test-nothing'
```

> [!EXPECTED]
>
> Nothing is printed.

### 2. Start the agent

> [!CAUTION]
>
> **Not testable yet.** This is the step that can't pass: the definition of
> `start` in PLAN.md requires a second line, on standard error,
> ``note: ssh won't find this agent yet; run `sshepherd config` ``, whenever
> neither the OS's own lookup, `SSH_AUTH_SOCK` nor an `IdentityAgent` line
> points `ssh` at the agent. sshepherd does not print it yet.

```powershell shell-windows
sshepherd start
```

> [!NOTE]
>
> The box below shows what sshepherd prints today. It has no `note:` line.

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the SSH_AUTH_SOCK value step 1 set

In this console, remove the `SSH_AUTH_SOCK` value step 1 set. Setup took out any
value it had before.

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK -ErrorAction SilentlyContinue
```

> [!EXPECTED]
>
> Nothing is printed.

### C2. Start the agent and delete the record

In the same console, start the agent if it is not running, then delete the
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

### C3. Confirm the agent is back as it was

Confirm the agent is back as it was.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running Automatic
```

### C4. Confirm SSH_AUTH_SOCK is not set

Confirm `SSH_AUTH_SOCK` is not set, as Setup left it.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

> [!EXPECTED]
>
> Nothing is printed.

### C5. Next

Go on to [04. Enable And Disable](../04-enable-and-disable/README.md).
