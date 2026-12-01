# 01. Report A Running Agent

## Purpose

This test checks that `sshepherd status` reports a running agent that starts
at boot: its state, its startup type and its pipe, then that `ssh` uses it,
with no next step and no warning. It passes when the output matches, and
Windows' own tools agree with the state, the startup type and the pipe, and
show that the service's `ssh-agent` is the only one running.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- No other SSH agent running: no Git for Windows `ssh-agent`, Pageant,
  1Password or Bitwarden SSH agent.
- No `IdentityAgent` line in `~/.ssh/config`. Setup checks this, and takes
  `SSH_AUTH_SOCK` out of this console if it is set.
- An ordinary console. No elevated rights are needed.

## Setup

This test only reads state, so there is nothing to record.

### S1. Make sure ssh looks for no other agent

The `ssh uses:` line in step 1 depends on where `ssh` looks for its agent: its
`IdentityAgent` setting first, then `SSH_AUTH_SOCK`, then the Windows pipe.
This takes `SSH_AUTH_SOCK` out of this console if it is set, then checks that
`ssh` has no `IdentityAgent` setting, using Windows' own `ssh`, which is the
one sshepherd asks. A new console gets `SSH_AUTH_SOCK` back if it is set for
your account, so run the rest of this test in this console. This stops with an
error if `ssh` has an `IdentityAgent` setting.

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

```text expected-result
SSH_AUTH_SOCK is not set, and ssh has no IdentityAgent setting
```

## Procedure

### 1. Run status

Ask sshepherd for the agent's status.

```powershell shell-windows
sshepherd status
```

```text expected-result
running (automatic) at \\.\pipe\openssh-ssh-agent
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

### 2. Check both lines are on standard output

Run status again with standard error hidden.

```powershell shell-windows
sshepherd status 2>$null
```

```text expected-result
running (automatic) at \\.\pipe\openssh-ssh-agent
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm the state and startup type with Windows

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result

 Status StartType
 ------ ---------
Running Automatic

```

### 4. Confirm the pipe with Windows

```powershell shell-windows
Test-Path \\.\pipe\openssh-ssh-agent
```

```text expected-result
True
```

### 5. Confirm that the Windows service serves the pipe

The first line prints the process ID of the service, and the second the ID of
every `ssh-agent` process running.

```powershell shell-windows
(Get-CimInstance Win32_Service -Filter "Name='ssh-agent'").ProcessId
```

> [!NOTE]
>
> Actual number will likely vary

```text expected-result
4120
```

```powershell shell-windows
(Get-Process ssh-agent).Id
```

> [!NOTE]
>
> Actual number will likely vary

```text expected-result
4120
```

## Cleanup

### C1. Get SSH_AUTH_SOCK back

Setup recorded nothing, so this is all there is to restore. If S1 took
`SSH_AUTH_SOCK` out of this console, close it: a new console gets it back.

### C2. Next

Go on to [02. Command Line](../02-command-line/README.md).
