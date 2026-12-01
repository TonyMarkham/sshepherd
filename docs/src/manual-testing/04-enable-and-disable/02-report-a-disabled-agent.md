# 02. Report A Disabled Agent

## Purpose

This test checks that `sshepherd status`, for a stopped agent that is
disabled, reports its state and startup type and gives the command that makes
it usable, `sshepherd enable --elevate`, as the next step. It passes when the
output matches, both lines are on standard output, and Windows shows the agent
stopped and disabled.

While the agent is stopped, nothing answers where `ssh` looks, so there is no
agent for an `ssh uses:` line to name. The definition of `status` gives no
wording for "`ssh` has no agent", which `MANUAL_TEST_win.md` lists as an open
question, so this test follows the code and `PLAN_win.md`: no `ssh uses:`
line at all.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [01. Report A Running Agent](../01-status/01-report-a-running-agent.md) has passed.
- [02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) has passed.
- [01. Disable A Running Agent](01-disable-a-running-agent.md)
  has passed.
- No other SSH agent running: no Git for Windows `ssh-agent`, Pageant,
  1Password or Bitwarden SSH agent.
- No `IdentityAgent` line in `~/.ssh/config`. Setup checks this, and takes
  `SSH_AUTH_SOCK` out of this console if it is set.
- Your ordinary test console for Setup and the Procedure, not one opened with
  **Run as administrator**: the last test's Cleanup had you open one, so go
  back to the test console. The Procedure needs no elevated rights. Setup
  disables and stops the agent through `--elevate` and two UAC prompts.
  Cleanup needs a console opened with **Run as administrator**.

## Setup

### S1. Make sure no other agent setting is in use

`SSH_AUTH_SOCK` and an `IdentityAgent` setting would each change what step 1
prints. This takes `SSH_AUTH_SOCK` out of this console if it is set, then
checks that `ssh` has no `IdentityAgent` setting. A new console gets
`SSH_AUTH_SOCK` back if it is set for your account, so run the rest of this
test in this console. This stops with an error if `ssh` has an `IdentityAgent`
setting.

```powershell shell-windows
& {
    if ($env:SSH_AUTH_SOCK) { Remove-Item Env:SSH_AUTH_SOCK }
    if ($env:SSH_AUTH_SOCK) { throw "SSH_AUTH_SOCK is still set to $env:SSH_AUTH_SOCK" }
    if (& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent') { throw "ssh has an IdentityAgent setting; this test needs none" }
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

### S3. Disable the agent, then stop it

Disable the agent, then stop it, so the test starts from a stopped, disabled
agent.

> [!CAUTION]
>
> The next two commands disable the agent and then stop it, so `ssh` and `git`
> can't use your keys until Cleanup starts the agent again.

> [!CAUTION]
>
> Disabling and stopping the service need administrator rights. Each
> `--elevate` below shows a UAC prompt: approve both. If you press **No** at
> either, sshepherd prints `the administrator prompt was declined`, followed by
> one code location in square brackets, and changes nothing: do
> not run the rest of Setup, and go straight to Cleanup.

```powershell shell-windows
sshepherd disable --elevate
```

```text expected-result __reconstructed__
disabled the SSH agent; it keeps running until `sshepherd stop` stops it
```

```powershell shell-windows
sshepherd stop --elevate
```

```text expected-result __reconstructed__
stopped the SSH agent; its keys are kept, and come back when it starts
```

## Procedure

### 1. Run status

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> There is no `ssh uses:` line, because nothing answers on the pipe while the
> agent is stopped.

```text expected-result __reconstructed__
stopped (disabled)
next: run `sshepherd enable --elevate`
```

### 2. Check both lines are on standard output

Run status again with standard error hidden. Both lines should still show,
because both are results, which go to standard output.

```powershell shell-windows
sshepherd status 2>$null
```

```text expected-result __reconstructed__
stopped (disabled)
next: run `sshepherd enable --elevate`
```

### 3. Confirm the state and startup type with Windows

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Stopped  Disabled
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

Go on to [03. Disable When Already Disabled](03-disable-when-already-disabled.md).
