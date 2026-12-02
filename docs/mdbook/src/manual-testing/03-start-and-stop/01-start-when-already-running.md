# 01. Start When Already Running

> [!PURPOSE]
>
> `sshepherd start`, when the agent is already running, says so with the pipe it serves, and changes nothing.

> [!SETUP]
>
> [Running Agent](../common/setup/running-agent.md)

### 1. Start the running agent

> [!WHY]
>
> This checks what `start` says when there is nothing to start.

```powershell shell-windows
sshepherd start
```

```text expected-result
the SSH agent is already running at \\.\pipe\openssh-ssh-agent
```

### 2. Check the line is on standard output

> [!WHY]
>
> This checks that the line is a result, written to standard output, not an error.

```powershell shell-windows
sshepherd start 2>$null
```

> [!NOTE]
>
> The line below still shows, because it is a result, which goes to standard output.

```text expected-result
the SSH agent is already running at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm with Windows that nothing changed

> [!WHY]
>
> This checks that `start` left the agent's state and startup type as the setup found them.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> The output below is the state the setup checked, so `start` changed nothing.

```text expected-result

 Status StartType
 ------ ---------
Running Automatic

```

> [!TEARDOWN]
>
> No teardown is needed.

> [!NEXT]
>
> [02. Stop A Running Agent](02-stop-a-running-agent.md)
