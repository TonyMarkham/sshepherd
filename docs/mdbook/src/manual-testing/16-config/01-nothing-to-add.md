# 01. Nothing To Add When ssh Finds The Agent

> [!PURPOSE]
>
> `sshepherd config`, when neither `SSH_AUTH_SOCK` nor an `IdentityAgent` line points `ssh` elsewhere, says there is nothing to add and leaves `~/.ssh/config` as it is.

> [!SETUP]
>
> [S61. Test SSH Config](../common/setup/S61-test-ssh-config.md)

### 1. Run config

> [!WHY]
>
> `ssh` already finds the agent by its usual pipe, so the file needs no block.

```powershell shell-windows
sshepherd config
```

```text expected-result __unverified__
nothing to add: ssh already finds the SSH agent
```

### 2. Check the test file is unchanged

> [!WHY]
>
> This checks `config` wrote nothing.

```powershell shell-windows
Get-Content "$HOME\.ssh\config"
```

```text expected-result __unverified__
Host sshepherd-test.invalid
    User sshepherd-test
```

> [!TEARDOWN]
>
> [T56. Test SSH Config](../common/teardown/T56-test-ssh-config.md)

> [!NEXT]
>
> [02. Dry Run Shows The Block](02-dry-run-shows-the-block.md)
