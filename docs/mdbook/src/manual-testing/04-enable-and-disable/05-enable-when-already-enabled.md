# 05. Enable When Already Enabled

> [!PURPOSE]
>
> `sshepherd enable`, on an agent that may already start, says so without asking for administrator rights, because there is nothing to change.

> [!SETUP]
>
> [S01. Alias](../common/setup/S01-alias.md)

### 1. Enable the enabled agent, without `--elevate`

> [!WHY]
>
> This checks what `enable` says when there is nothing to change.

```powershell shell-windows
sshepherd enable
```

```text expected-result __unverified__
the SSH agent is already enabled
```

### 2. Confirm with Windows that nothing changed

> [!WHY]
>
> This checks that the agent is still running and starting at boot.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```

> [!TEARDOWN]
>
> No teardown is needed.

> [!NEXT]
>
> [05. Autostart](../05-autostart/README.md)
