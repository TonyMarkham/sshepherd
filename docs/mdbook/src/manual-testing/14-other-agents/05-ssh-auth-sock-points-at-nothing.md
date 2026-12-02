# 05. SSH_AUTH_SOCK Points At Nothing

> [!PURPOSE]
>
> When `SSH_AUTH_SOCK` names a pipe nobody serves, so `ssh` has no agent at all, `sshepherd status` reports the Windows agent's own state and names no agent for `ssh`, because nothing answers where `ssh` looks.

> [!SETUP]
>
> [S57. Unset SSH_AUTH_SOCK And Free Test Pipe](../common/setup/S57-unset-ssh-auth-sock-and-free-test-pipe.md)

### 1. Point SSH_AUTH_SOCK at a pipe nobody serves

> [!WHY]
>
> `ssh` in this console then looks for an agent where there is none.

```powershell shell-windows
$env:SSH_AUTH_SOCK = '\\.\pipe\sshepherd-test-nothing'
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
\\.\pipe\sshepherd-test-nothing
```

### 2. Run status

> [!WHY]
>
> This checks what `status` says when `ssh` has no agent.

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> The [`status` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-status) gives no wording for "`ssh` has no agent", as the [Windows plan's `status` section](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN_win.md#feature-status) notes, and the [earlier Windows manual test](https://github.com/TonyMarkham/sshepherd/blob/main/MANUAL_TEST_win.md#problems-this-test-already-knows-about) lists it as open question 6.
>
> The definition is open there, not the code: note what you think `status` should say.
>
> The box is what the code prints today.
>
> There is no `ssh uses:` line, because nothing answers at `\\.\pipe\sshepherd-test-nothing`, no `also found:` line, and no `warning:` or `next:` line.

```text expected-result __unverified__
running (automatic) at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm that ssh really has no agent

> [!WHY]
>
> Windows' own `ssh-add` reads `SSH_AUTH_SOCK` as `ssh` does.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result __unverified__
Error connecting to agent: No such file or directory
```

> [!TEARDOWN]
>
> [T53. Unset SSH_AUTH_SOCK And Free Test Pipe](../common/teardown/T53-unset-ssh-auth-sock-and-free-test-pipe.md)

> [!NEXT]
>
> [06. 1Password Or Bitwarden In Use](06-one-password-or-bitwarden-in-use.md)
