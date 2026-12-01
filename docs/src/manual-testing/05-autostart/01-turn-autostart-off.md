# 01. Turn Autostart Off

## Purpose

This test checks that `sshepherd autostart off --elevate`, on an agent that
starts at boot, makes it start only when asked, says so, and leaves the
running agent running. It passes when the message matches, and both
`sshepherd status` and Windows show the agent running with startup type
Manual.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [01. Report A Running Agent](../01-status/01-report-a-running-agent.md) has passed.
- No other SSH agent running: no Git for Windows `ssh-agent`, Pageant,
  1Password or Bitwarden SSH agent.
- `SSH_AUTH_SOCK` not set in this console, and no `IdentityAgent` line in
  `~/.ssh/config`.
- Your ordinary test console for Setup and the Procedure, not one opened with
  **Run as administrator**: if an earlier test's Cleanup had you open one, go
  back to the test console. Step 1 needs administrator rights, which it gets
  through `--elevate` and a UAC prompt. Cleanup needs a console opened with
  **Run as administrator**.

## Setup

### S1. Record the agent's state and startup type

Record the agent's state and startup type, so Cleanup can put them back. This
stops with an error, and records nothing, if a record from an earlier test is
still there.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run that test's Cleanup first" }
    $service = Get-Service ssh-agent
    "$($service.Status) $($service.StartType)" | Set-Content $record
    Get-Content $record
}
```

> [!WARNING]
>
> If it stopped, do not go on: run the Cleanup of the last test whose Cleanup you
> did not finish, then start this Setup again.

```text expected-result __reconstructed__
Running Automatic
```

## Procedure

### 1. Turn autostart off

> [!CAUTION]
>
> This stops the agent from starting by itself at the next boot. Cleanup puts
> its startup type back.

> [!CAUTION]
>
> Changing the service's startup type needs administrator rights. `--elevate`
> shows a UAC prompt: approve it. If you press **No** instead, sshepherd prints
> `the administrator prompt was declined`, followed by one code location in
> square brackets, and changes nothing: stop the test there and
> go straight to Cleanup.

```powershell shell-windows
sshepherd autostart off --elevate
```

```text expected-result __reconstructed__
turned autostart off: the SSH agent now starts only when asked
```

### 2. Check what status reports

Only the first line of `status` matters here.

```powershell shell-windows
@(sshepherd status)[0]
```

```text expected-result __reconstructed__
running (manual) at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm with Windows

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running    Manual
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Put back the agent's state and startup type

Put back the state and startup type Setup recorded, then delete the record. If
there is no record, this changes nothing.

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

> [!NOTE]
>
> If Setup printed a different line, the table shows that state instead.

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running Automatic
```

Then close the administrator console.

### C3. Next

Go on to [02. Autostart Already Off](02-autostart-already-off.md).
