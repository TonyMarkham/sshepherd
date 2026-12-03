# 05. Start Warns When ssh Uses Another Agent

> [!PURPOSE]
>
> `sshepherd start`, after starting the agent, says how to fix it when `ssh` won't find that agent because `SSH_AUTH_SOCK` points somewhere else.

> [!SETUP]
>
> [S02. Stopped Agent](../common/setup/S02-stopped-agent.md)

### 1. Point ssh in this console at another agent

> [!WHY]
>
> Nothing serves this pipe, so `ssh` in this console will not find the Windows agent.

```powershell shell-windows
$env:SSH_AUTH_SOCK = '\\.\pipe\sshepherd-test-nothing'
```

```text expected-result __unverified__
```

### 2. Start the agent

> [!WHY]
>
> This checks that `start` says how to make `ssh` find the agent it started.

```powershell shell-windows
sshepherd start
```

> [!NOTE]
>
> The second line, the `note:`, goes to standard error.

```text expected-result __unverified__
started the SSH agent at \\.\pipe\openssh-ssh-agent
note: ssh won't find this agent yet; run `sshepherd config`
```

> [!TEARDOWN]
>
> [T01. Stopped Agent](../common/teardown/T01-stopped-agent.md)

> [!NEXT]
>
> [04. Enable And Disable](../04-enable-and-disable/README.md)
