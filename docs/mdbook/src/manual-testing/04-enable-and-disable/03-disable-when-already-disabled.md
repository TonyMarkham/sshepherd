# 03. Disable When Already Disabled

> [!PURPOSE]
>
> `sshepherd disable`, on an agent that is already disabled, says so without asking for administrator rights, and still says that the running agent keeps running until `sshepherd stop` stops it.

> [!SETUP]
>
> [S05. Disabled Agent](../common/setup/S05-disabled-agent.md)

### 1. Disable the disabled agent, without `--elevate`

> [!WHY]
>
> This checks what `disable` says when there is nothing to change.

```powershell shell-windows
sshepherd disable
```

```text expected-result __unverified__
the SSH agent is already disabled; it keeps running until `sshepherd stop` stops it
```

### 2. Confirm with Windows that nothing changed

> [!WHY]
>
> This checks that `disable` left the agent running and disabled.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running  Disabled
```

> [!TEARDOWN]
>
> [T03. Startup Type](../common/teardown/T03-startup-type.md)

> [!NEXT]
>
> [04. Enable Leaves Autostart Alone](04-enable-leaves-autostart-alone.md)
