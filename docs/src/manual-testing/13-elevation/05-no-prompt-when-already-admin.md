# 05. No Prompt When Already An Administrator

## Purpose

This test checks that `--elevate`, given in a console that already has
administrator rights, shows no UAC prompt and just runs the command. It uses
`status`, which changes nothing. It passes when no prompt appears, and the
status lines print as usual.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [02. Output Appears In The Same Console](02-output-in-the-same-console.md) has
  passed.
- No other SSH agent running: no Git for Windows `ssh-agent`, Pageant,
  1Password or Bitwarden SSH agent.
- `SSH_AUTH_SOCK` not set in the administrator console, and no
  `IdentityAgent` line in `~/.ssh/config`.
- A PowerShell 7 console opened with **Run as administrator**, where you have
  changed to the root of the sshepherd repository and set the `sshepherd`
  alias, as [Before You Start](../README.md#before-you-start) says. Opening
  the console shows a UAC prompt of its own; that one is expected. Setup and
  step 1 need elevated rights and run in this console.

## Setup

This test only reads state, so there is nothing to record.

### S1. Check this console is elevated

Check that this console is elevated.

> [!CAUTION]
>
> This whole test only works in a PowerShell 7 console opened with
> **Run as administrator**: in an ordinary console the rest of the test means
> nothing. Opening that console shows a UAC prompt: approve it. If you decline
> it, no administrator console opens and nothing has changed, so open one
> again and approve the prompt before you go on.

```powershell shell-windows
([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
```

> [!WARNING]
>
> If it prints `False`, this console is not elevated: open a PowerShell 7
> console with **Run as administrator**, change to the root of the repository,
> set the `sshepherd` alias as [Before You Start](../README.md#before-you-start)
> says, and check again there. Do not go on until it prints `True`.

```text expected-result __reconstructed__
True
```

## Procedure

### 1. Run status with elevate

> [!CAUTION]
>
> This does not work in an ordinary console: there, `--elevate` shows a UAC
> prompt and the test fails. Run this in the console opened with
> **Run as administrator**, which already has the rights `--elevate` would ask
> for.

```powershell shell-windows
sshepherd status --elevate
```

> [!NOTE]
>
> No UAC prompt appears, and the lines below print at once.

```text expected-result __reconstructed__
running (automatic) at \\.\pipe\openssh-ssh-agent
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Close the administrator console

Close the administrator console you opened for this test, and go back to your
ordinary test console.

### C2. Next

Go on to [14. Other Agents](../14-other-agents/README.md).
