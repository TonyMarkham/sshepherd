# 04. Autostart Already On

> [!PURPOSE]
>
> `sshepherd autostart on`, on an agent that already starts by itself, says so without asking for administrator rights, because there is nothing to change.

> [!SETUP]
>
> [S01. Alias](../common/setup/S01-alias.md)

### 1. Turn autostart on, without `--elevate`

> [!WHY]
>
> This checks what `autostart on` says when there is nothing to change.

```powershell shell-windows
sshepherd autostart on
```

```text expected-result __unverified__
the SSH agent already starts by itself
```

### 2. Confirm with Windows that nothing changed

> [!WHY]
>
> This checks that the startup type is still Automatic.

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
> [05. Autostart Refuses A Disabled Agent](05-autostart-refuses-a-disabled-agent.md)
