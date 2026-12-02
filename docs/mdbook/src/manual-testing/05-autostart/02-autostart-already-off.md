# 02. Autostart Already Off

> [!PURPOSE]
>
> `sshepherd autostart off`, on an agent that already starts only when asked, says so without asking for administrator rights, because there is nothing to change.

> [!SETUP]
>
> [Manual Agent](../common/setup/manual-agent.md)

### 1. Turn autostart off again, without `--elevate`

> [!WHY]
>
> This checks what `autostart off` says when there is nothing to change.

```powershell shell-windows
sshepherd autostart off
```

```text expected-result __unverified__
the SSH agent already starts only when asked
```

### 2. Confirm with Windows that nothing changed

> [!WHY]
>
> This checks that the startup type is still Manual.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running    Manual
```

> [!TEARDOWN]
>
> [Manual Agent](../common/teardown/manual-agent.md)

> [!NEXT]
>
> [03. Turn Autostart On](03-turn-autostart-on.md)
