# 05. SSH_AUTH_SOCK Points At Nothing

> [!NOTE]
>
> The Other Agents tests are optional, but this one needs no other program, so
> run it on every machine.

## Purpose

This test checks what `sshepherd status` reports when `SSH_AUTH_SOCK` names a
pipe nobody serves, so `ssh` has no agent at all: it reports the Windows
agent's own state, and names no agent for `ssh`, because nothing answers where
`ssh` looks. It passes when the output matches, and Windows' own `ssh-add`
confirms that `ssh` has no agent there.

The [`status` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-status)
gives no wording for "`ssh` has no agent", as the
[Windows plan's `status` section](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN_win.md#feature-status)
notes, and the
[earlier Windows manual test](https://github.com/TonyMarkham/sshepherd/blob/main/MANUAL_TEST_win.md#problems-this-test-already-knows-about)
lists it as open question 6. The definition is open there, not the code: note
what you think `status` should say.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- No pipe named `sshepherd-test-nothing`, which no program serves.
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Record that SSH_AUTH_SOCK is not set

This test changes `SSH_AUTH_SOCK` in this console only, so record that it is
not set now. If anything follows the `=`, open a new console, change to the
root of the repository, set the `sshepherd` alias as
[Before You Start](../README.md#before-you-start) says, and check again.

```powershell shell-windows
"SSH_AUTH_SOCK=$env:SSH_AUTH_SOCK"
```

```text expected-result __reconstructed__
SSH_AUTH_SOCK=
```

### S2. Check that no program serves the test pipe

Then check that no program serves a pipe named `sshepherd-test-nothing`.

```powershell shell-windows
Test-Path \\.\pipe\sshepherd-test-nothing
```

> [!WARNING]
>
> If it prints `True`, a program serves that pipe, and this test can't show a
> pipe nobody serves: quit that program, then check again. Do not go on until
> it prints `False`.

```text expected-result __reconstructed__
False
```

## Procedure

### 1. Point SSH_AUTH_SOCK at a pipe nobody serves

```powershell shell-windows
$env:SSH_AUTH_SOCK = '\\.\pipe\sshepherd-test-nothing'
$env:SSH_AUTH_SOCK
```

```text expected-result __reconstructed__
\\.\pipe\sshepherd-test-nothing
```

### 2. Run status

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> The definition gives no wording for "`ssh` has no agent", so the box is what
> the code prints today.
>
> There is no `ssh uses:` line, because nothing answers at
> `\\.\pipe\sshepherd-test-nothing`, no `also found:` line, and no `warning:`
> or `next:` line. Only the one line below prints.

```text expected-result __reconstructed__
running (automatic) at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm that ssh really has no agent

Windows' own `ssh-add` reads `SSH_AUTH_SOCK` as `ssh` does.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result __reconstructed__
Error connecting to agent: No such file or directory
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Take SSH_AUTH_SOCK out of this console

Take `SSH_AUTH_SOCK` out of this console again, as Setup recorded it.

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK -ErrorAction SilentlyContinue
"SSH_AUTH_SOCK=$env:SSH_AUTH_SOCK"
```

```text expected-result __reconstructed__
SSH_AUTH_SOCK=
```

### C2. Next

Go on to [06. 1Password Or Bitwarden In Use](06-one-password-or-bitwarden-in-use.md).
