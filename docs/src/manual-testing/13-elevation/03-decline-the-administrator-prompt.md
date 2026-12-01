# 03. Decline The Administrator Prompt

## Purpose

This test checks that declining the UAC prompt that `--elevate` shows is
reported with an error saying so, and runs nothing. It uses `stop`, so you can
see the command did not run. It passes when the error matches, and the agent
is still running.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [01. Refuse Without Elevate](01-refuse-without-elevate.md) has passed.
- An ordinary console for Setup, the Procedure and Cleanup. Step 1 shows a
  UAC prompt that you decline.

## Setup

### S1. Check this console is not elevated

Check that this console is not elevated, before anything else: in an elevated
console `--elevate` shows no prompt, and step 1 would stop the agent.

```powershell shell-windows
([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
```

> [!WARNING]
>
> If it prints `True`, close this console, open an ordinary one, change to the
> root of the repository, set the `sshepherd` alias as
> [Before You Start](../README.md#before-you-start) says, and check again. Do
> not go on until it prints `False`.

```text expected-result __reconstructed__
False
```

### S2. Record the agent's state and startup type

The test is meant to change nothing, but if the prompt is approved by mistake,
the agent stops. Record the agent's state and startup type, so Cleanup can put
them back. This stops with an error, and records nothing, if a record from an
earlier test is still there, or if the agent is not running with startup type
Automatic, as [Before You Start](../README.md#before-you-start) needs.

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

## Procedure

### 1. Run stop with elevate, and decline the prompt

> [!CAUTION]
>
> `--elevate` shows a UAC prompt. Choose **No**: declining it is what this
> test checks.

> [!CAUTION]
>
> Approving the prompt stops the agent, so `ssh` and `git` cannot use your keys
> until it starts again. If you approve it by mistake, go straight to Cleanup,
> which starts the agent again, then run this test again from its Setup.

```powershell shell-windows
sshepherd stop --elevate
```

> [!NOTE]
>
> The line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code.

```text expected-result __reconstructed__
the administrator prompt was declined
```

### 2. Confirm with Windows that stop did not run

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running Automatic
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

### C3. Next

Go on to [04. The Elevated Copy Sees Your Keys](04-elevated-copy-sees-your-keys.md).
