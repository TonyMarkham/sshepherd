# 03. Find Pageant

> [!NOTE]
>
> This test is optional. It needs PuTTY 0.75 or later. If you don't have it,
> skip this test and Pageant In Use, which needs PuTTY and this test: go on to
> [05. SSH_AUTH_SOCK Points At Nothing](05-ssh-auth-sock-points-at-nothing.md).

## Purpose

This test checks that `sshepherd status` finds PuTTY's Pageant by its pipe,
`\\.\pipe\pageant.` followed by your user name and a hash, and lists it with
an `also found:` line, while still saying `ssh` uses the Windows service, with
no warning. It passes when the output matches, and the pipe `status` names is
the one Windows lists.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- PuTTY 0.75 or later, with `pageant.exe` in `C:\Program Files\PuTTY`, where
  PuTTY's installer puts it. Earlier versions serve no pipe.
- Pageant not running at the start.
- An ordinary console. No elevated rights are needed.

## Setup

This test starts Pageant, and changes nothing else.

### S1. Record that Pageant is not running

Record that Pageant is not running, so Cleanup quits only the Pageant this
test starts. This stops with an error, and records nothing, if a record from
an earlier run is still there or Pageant is already running.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-find-pageant.txt"
    if (Test-Path $record) { throw "$record is left from an earlier run of this test; run its Cleanup first" }
    if (Get-Process pageant -ErrorAction SilentlyContinue) { throw "Pageant is already running; quit it from its tray icon, then run Setup again" }
    'not-running' | Set-Content $record
    Get-Content $record
}
```

> [!WARNING]
>
> If it stopped, do what its message says, then start this Setup again.

```text expected-result __reconstructed__
not-running
```

## Procedure

### 1. Start Pageant

```powershell shell-windows
& "$env:ProgramFiles\PuTTY\pageant.exe"
```

> [!EXPECTED]
>
> Pageant's icon appears in the notification area, and the console is free
> again at once.

### 2. Confirm Pageant's pipe with Windows

```powershell shell-windows
(Get-ChildItem \\.\pipe\ | Where-Object Name -like 'pageant*').Name
```

> [!NOTE]
>
> Your user name shows in place of `tester`, and your own hash in place of the
> one below.

```text expected-result __reconstructed__
pageant.tester.0f6c3d9e2b7a41858c5e9d0b3a7f2e1c64d8b0a9f3e2c1d7b6a5948372615e0d
```

### 3. Run status

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> Your user name shows in place of `tester`, and your own hash in place of the
> one below.
>
> There is no `warning:` line, because `ssh` still uses the Windows service,
> and no `next:` line.
>
> The pipe on the `also found:` line below is `\\.\pipe\` followed by the name
> step 2 listed.

```text expected-result __reconstructed__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Pageant at \\.\pipe\pageant.tester.0f6c3d9e2b7a41858c5e9d0b3a7f2e1c64d8b0a9f3e2c1d7b6a5948372615e0d
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

### 4. Check every line is on standard output

```powershell shell-windows
sshepherd status 2>$null
```

> [!NOTE]
>
> Your user name and hash show in place of the ones below, as in step 3.

```text expected-result __reconstructed__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Pageant at \\.\pipe\pageant.tester.0f6c3d9e2b7a41858c5e9d0b3a7f2e1c64d8b0a9f3e2c1d7b6a5948372615e0d
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Quit Pageant

Quit Pageant, which Setup recorded was not running before this test, then
delete the record. If there is no record, this quits nothing and says so.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-find-pageant.txt"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so Pageant is left as it is"; return }
    Get-Process pageant -ErrorAction SilentlyContinue | Stop-Process
    Remove-Item $record
}
```

> [!EXPECTED]
>
> This prints nothing when it quits Pageant. If there is no record, it prints
> only a warning that the record is missing, and quits nothing.

### C2. Confirm Pageant and its pipe are gone

Then confirm Pageant and its pipe are gone.

```powershell shell-windows
Get-Process pageant -ErrorAction SilentlyContinue
Get-ChildItem \\.\pipe\ | Where-Object Name -like 'pageant*'
```

> [!EXPECTED]
>
> Nothing is printed.

### C3. Next

Go on to [04. Pageant In Use](04-pageant-in-use.md).
