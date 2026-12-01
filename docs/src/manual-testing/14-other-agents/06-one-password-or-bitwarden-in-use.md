# 06. 1Password Or Bitwarden In Use

> [!NOTE]
>
> This test is optional. It needs 1Password or Bitwarden, with its SSH agent.
> If you have neither, skip this test: it is the last test, so you have
> finished [Manual Testing](../README.md).

## Purpose

This test checks that `sshepherd status`, while 1Password's or Bitwarden's SSH
agent serves the Windows agent's pipe, names that app as the program on the
pipe, says `ssh` uses it, and warns on standard error that `ssh` uses an agent
sshepherd doesn't manage. These apps can serve the pipe only while the Windows
agent is stopped and disabled, so `status` also reports the Windows agent as
stopped and disabled, with its next step. It passes when the output matches,
and the warning is on standard error.

The definition says a conflict is shown "with its fix", but the warning it
words names no fix. This test checks the worded warning; the fix is an open
question in the definition, not a failure here.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- 1Password or Bitwarden installed, with its SSH agent setting turned off at
  the start.
- [02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) and
  [01. Disable A Running Agent](../04-enable-and-disable/01-disable-a-running-agent.md)
  have passed, because Setup uses `stop` and `disable`.
- An ordinary console for Setup and the Procedure. Setup needs administrator
  rights, which it gets through `--elevate` and UAC prompts. Part of Cleanup
  needs a console opened with **Run as administrator**, as Cleanup says.

## Setup

### S1. Record the agent's state and startup type

Record the agent's state and startup type, so Cleanup can put them back. This
stops with an error, and records nothing, if a record from an earlier test is
still there. It also stops, recording nothing, if the agent is not running with
startup type Automatic, as [Before You Start](../README.md#before-you-start)
needs.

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

### S2. Stop the Windows agent

Then stop and disable the Windows agent, so the app can serve its pipe.

> [!CAUTION]
>
> This stops and disables the Windows agent, so `ssh` and `git` cannot use its
> keys until Cleanup puts it back as recorded above.

First stop the Windows agent.

> [!CAUTION]
>
> Stopping the service needs administrator rights. `--elevate` shows a UAC
> prompt: approve it. If you decline it, sshepherd prints
> `the administrator prompt was declined`, followed by one code location in
> square brackets, and changes nothing: run `sshepherd stop --elevate` again,
> and approve the prompt.

```powershell shell-windows
sshepherd stop --elevate
```

```text expected-result __reconstructed__
stopped the SSH agent; its keys are kept, and come back when it starts
```

### S3. Disable the Windows agent

Then disable it.

> [!CAUTION]
>
> Disabling the service needs administrator rights. `--elevate` shows a UAC
> prompt: approve it. If you decline it, sshepherd prints
> `the administrator prompt was declined`, followed by one code location in
> square brackets, and changes nothing: run `sshepherd disable --elevate`
> again, and approve the prompt.

```powershell shell-windows
sshepherd disable --elevate
```

> [!NOTE]
>
> The agent is already stopped, so nothing follows `disabled the SSH agent`.

```text expected-result __reconstructed__
disabled the SSH agent
```

### S4. Check the Windows agent is stopped and disabled

Then check with Windows that the Windows agent is stopped and disabled.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!WARNING]
>
> If it is not, run again whichever of `sshepherd stop --elevate` and
> `sshepherd disable --elevate` did not take effect, then check again. Do not
> go on until it shows `Stopped` and `Disabled`.

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Stopped  Disabled
```

### S5. Turn on the app's SSH agent

Then turn on the app's SSH agent, by the app's own instructions.

### S6. Check the pipe is served

Then check with Windows that the pipe is served while the agent is stopped, and
that the app is running. First check the pipe is served.

```powershell shell-windows
Test-Path \\.\pipe\openssh-ssh-agent
```

> [!WARNING]
>
> If it prints `False`, the app's SSH agent is not on yet: turn it on, by the
> app's own instructions, and check again. Do not go on until it prints
> `True`.

```text expected-result __reconstructed__
True
```

### S7. Check the app is running

Then check the app is running.

```powershell shell-windows
Get-Process 1Password, Bitwarden -ErrorAction SilentlyContinue
```

> [!EXPECTED]
>
> One or more rows named `1Password` or `Bitwarden`: these apps usually run
> several processes. Their numbers differ on every machine.

## Procedure

### 1. Run status

```powershell shell-windows
sshepherd status
```

With 1Password:

```text expected-result __reconstructed__
stopped (disabled)
also found: 1Password at \\.\pipe\openssh-ssh-agent
ssh uses: 1Password at \\.\pipe\openssh-ssh-agent
warning: ssh uses 1Password, not the agent sshepherd manages
next: run `sshepherd enable --elevate`
```

With Bitwarden:

```text expected-result __reconstructed__
stopped (disabled)
also found: Bitwarden at \\.\pipe\openssh-ssh-agent
ssh uses: Bitwarden at \\.\pipe\openssh-ssh-agent
warning: ssh uses Bitwarden, not the agent sshepherd manages
next: run `sshepherd enable --elevate`
```

### 2. Check the warning is on standard error

`2>$null` hides what goes to standard error, so a `warning:` line on standard
error does not show.

```powershell shell-windows
sshepherd status 2>$null
```

> [!NOTE]
>
> The `warning:` line is gone.

With 1Password:

```text expected-result __reconstructed__
stopped (disabled)
also found: 1Password at \\.\pipe\openssh-ssh-agent
ssh uses: 1Password at \\.\pipe\openssh-ssh-agent
next: run `sshepherd enable --elevate`
```

With Bitwarden:

```text expected-result __reconstructed__
stopped (disabled)
also found: Bitwarden at \\.\pipe\openssh-ssh-agent
ssh uses: Bitwarden at \\.\pipe\openssh-ssh-agent
next: run `sshepherd enable --elevate`
```

### 3. Confirm the app's agent is untouched

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> `ssh-add` answers from the app's agent: it lists the keys the app offers, or
> says the agent has no identities. It does not fail to connect.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Turn off the app's SSH agent

First turn off the app's SSH agent, by the app's own instructions, so the pipe
is free for the Windows agent.

### C2. Check whether the Windows agent is stopped

Then, in the ordinary test console, check whether the Windows agent is
stopped.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> The output below is the state Setup left. If Setup stopped before `stop` took effect, the
> table shows `Running Automatic`; if it stopped before `disable` took effect,
> `Stopped Automatic`.

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Stopped  Disabled
```

### C3. Confirm the pipe is gone

Only if `Status` shows `Stopped`, confirm the pipe is gone. Any other `Status`
means the Windows agent serves the pipe, so there is nothing to check.

```powershell shell-windows
Test-Path \\.\pipe\openssh-ssh-agent
```

> [!WARNING]
>
> If it prints `True`, the app still serves the pipe: turn its SSH agent off,
> and check again. Do not go on until it prints `False`.

```text expected-result __reconstructed__
False
```

### C4. Put back the agent's state and startup type

Put back the state and startup type Setup recorded, then delete the record. If
there is no record, this changes nothing and says so.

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

### C5. Confirm the agent is back as it was

Then confirm the agent is back as it was.

> [!CAUTION]
>
> Run this in the same **Run as administrator** console as the block above.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running Automatic
```

Then close the administrator console.

### C6. Next

This is the last test in [Manual Testing](../README.md).
