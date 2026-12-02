# 04. Start A Stopped Agent

> [!PURPOSE]
>
> `sshepherd start` starts a stopped agent without administrator rights, waits until it accepts connections, and says it started, with its pipe.

> [!SETUP]
>
> [Stopped Default Agent](../common/setup/stopped-default-agent.md)

### 1. Start the agent

> [!WHY]
>
> This checks that `start` starts the agent without `--elevate` and names its pipe.

> [!NOTE]
>
> Starting the service needs no administrator rights on Windows, so this has no `--elevate`.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### 2. Check the agent accepts connections

> [!WHY]
>
> This checks that the agent `start` said it had started accepts connections.

> [!NOTE]
>
> This connects to the agent with Windows' own `ssh-add`, which lists the keys it holds.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or `The agent has no identities.`
>
> There is no `Error connecting to agent` message.

### 3. Confirm with Windows that the agent is running

> [!WHY]
>
> This checks that Windows agrees the agent is running, and that its startup type did not change.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> Starting the agent did not change how it starts.

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```

### 4. Confirm with Windows that the pipe is back

> [!WHY]
>
> This checks that the started agent serves its pipe again.

```powershell shell-windows
Test-Path \\.\pipe\openssh-ssh-agent
```

```text expected-result __unverified__
True
```

> [!TEARDOWN]
>
> [Stopped Default Agent](../common/teardown/stopped-default-agent.md)

> [!NEXT]
>
> [05. Start Warns When ssh Uses Another Agent](05-start-warns-when-ssh-uses-another-agent.md)
