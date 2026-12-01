# 02. Output Appears In The Same Console

## Purpose

This test checks that a command run with `--elevate` from an ordinary console
asks for administrator rights through the UAC prompt, then shows the elevated
command's output in the console it was run from, not in a new window. It uses
`status`, which changes nothing. It passes when the prompt appears, the status
lines appear in this console, and no other console window opens.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [01. Report A Running Agent](../01-status/01-report-a-running-agent.md) has passed.
- No other SSH agent running: no Git for Windows `ssh-agent`, Pageant,
  1Password or Bitwarden SSH agent.
- `SSH_AUTH_SOCK` not set in this console, and no `IdentityAgent` line in
  `~/.ssh/config`.
- An ordinary console. Step 1 gets administrator rights through `--elevate`
  and a UAC prompt.

## Setup

This test only reads state, even with administrator rights, so there is
nothing to record.

### S1. Check this console is not elevated

Check that this console is not elevated: in an elevated console `--elevate`
shows no prompt, and the test means nothing.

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

## Procedure

### 1. Run status with elevate

> [!CAUTION]
>
> `--elevate` shows a UAC prompt: approve it. If you decline it, sshepherd
> prints `the administrator prompt was declined` instead of the status lines:
> run the command again, and approve the prompt.

```powershell shell-windows
sshepherd status --elevate
```

> [!NOTE]
>
> The UAC prompt names sshepherd, and the two lines below appear in this console
> once you approve it. No other console window opens, not even briefly.

```text expected-result __reconstructed__
running (automatic) at \\.\pipe\openssh-ssh-agent
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

## Cleanup

### C1. Nothing to restore

Setup recorded nothing, so there is nothing to restore.

### C2. Next

Go on to [03. Decline The Administrator Prompt](03-decline-the-administrator-prompt.md).
