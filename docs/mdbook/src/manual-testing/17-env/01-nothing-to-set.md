# 01. Nothing To Set In PowerShell

> [!PURPOSE]
>
> `sshepherd env` in PowerShell, with `SSH_AUTH_SOCK` unset, says on standard error that there is nothing to set, and prints nothing on standard output.

> [!SETUP]
>
> [S57. Unset SSH_AUTH_SOCK And Free Test Pipe](../common/setup/S57-unset-ssh-auth-sock-and-free-test-pipe.md)

### 1. Run env

> [!WHY]
>
> `ssh` finds the agent by its usual pipe when `SSH_AUTH_SOCK` is unset, so there is nothing to set.

```powershell shell-windows
sshepherd env
```

```text expected-result __unverified__
nothing to set: ssh finds the SSH agent without SSH_AUTH_SOCK
```

### 2. Check standard output is empty

> [!WHY]
>
> `2>$null` hides what goes to standard error, so piping `env` into `Invoke-Expression` runs nothing.

```powershell shell-windows
sshepherd env 2>$null
```

```text expected-result __unverified__
```

> [!TEARDOWN]
>
> [T53. Unset SSH_AUTH_SOCK And Free Test Pipe](../common/teardown/T53-unset-ssh-auth-sock-and-free-test-pipe.md)

> [!NEXT]
>
> [02. Point SSH_AUTH_SOCK At The Agent](02-point-ssh-auth-sock-at-the-agent.md)
