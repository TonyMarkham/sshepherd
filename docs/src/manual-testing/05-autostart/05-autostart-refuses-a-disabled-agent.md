# 05. Autostart Refuses A Disabled Agent

## Purpose

This test checks that `sshepherd autostart on` and `sshepherd autostart off`
refuse a disabled agent with the error that names
`sshepherd enable --elevate`, and do not enable it themselves. It passes when
both print that error, `sshepherd autostart on` prints it on standard error,
and Windows still shows the agent disabled.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [01. Disable A Running Agent](../04-enable-and-disable/01-disable-a-running-agent.md)
  has passed.
- Your ordinary test console for Setup and the Procedure, not one opened with
  **Run as administrator**: if an earlier test's Cleanup had you open one, go
  back to the test console. The Procedure needs no elevated rights. Setup
  disables the agent through `--elevate` and a UAC prompt. Cleanup needs a
  console opened with **Run as administrator**.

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

### S2. Disable the agent

Disable the agent, leaving it running, so the test starts from a disabled
agent.

> [!CAUTION]
>
> The next command disables the agent. It keeps running, so `ssh` and `git` can
> still use your keys, but if it stops before Cleanup, it can't start again,
> and they can't use your keys until Cleanup starts it.

> [!CAUTION]
>
> Changing the service's startup type needs administrator rights. `--elevate`
> shows a UAC prompt: approve it. If you press **No** instead, sshepherd prints
> `the administrator prompt was declined`, followed by one code location in
> square brackets, and changes nothing: do not go on, and go
> straight to Cleanup.

```powershell shell-windows
sshepherd disable --elevate
```

```text expected-result __reconstructed__
disabled the SSH agent; it keeps running until `sshepherd stop` stops it
```

## Procedure

### 1. Turn autostart on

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

### 2. Turn autostart off

```powershell shell-windows
sshepherd autostart off
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code.

```text expected-result __reconstructed__
the SSH agent is disabled; run `sshepherd enable --elevate` first
```

### 3. Check the error is on standard error

Run `autostart on` again with standard error hidden. The error goes to
standard error, so nothing should be printed.

```powershell shell-windows
sshepherd autostart on 2>$null
```

> [!EXPECTED]
>
> Nothing is printed.

### 4. Confirm with Windows that the agent is still disabled

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running  Disabled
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

Go on to [06. List Keys](../06-list-keys/README.md).
