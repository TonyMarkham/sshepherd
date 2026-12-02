# 03. Stop When Already Stopped

> [!PURPOSE]
>
> `sshepherd stop`, when the agent is already stopped, says so without needing administrator rights, because there is nothing to change.

> [!SETUP]
>
> [Stopped Agent](../common/setup/stopped-agent.md)

### 1. Stop the stopped agent, without `--elevate`

> [!WHY]
>
> This checks that `stop` reports a stopped agent without asking for administrator rights.

```powershell shell-windows
sshepherd stop
```

```text expected-result
the SSH agent is already stopped
```

### 2. Confirm with Windows that the agent is still stopped

> [!WHY]
>
> This checks that `stop` changed nothing.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result
 Status StartType
 ------ ---------
Stopped Automatic
```

> [!TEARDOWN]
>
> [Stopped Agent](../common/teardown/stopped-agent.md)

> [!NEXT]
>
> [04. Start A Stopped Agent](04-start-a-stopped-agent.md)
