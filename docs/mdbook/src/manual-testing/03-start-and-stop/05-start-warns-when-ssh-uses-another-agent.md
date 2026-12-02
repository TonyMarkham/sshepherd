# 05. Start Warns When ssh Uses Another Agent

> [!PURPOSE]
>
> `sshepherd start`, after starting the agent, says how to fix it when `ssh` won't find that agent because `SSH_AUTH_SOCK` points somewhere else.

> [!CAUTION]
>
> **Not testable yet.**
>
> PLAN.md's definition of `start` requires a `note:` line naming `sshepherd config` when `ssh` won't find the agent, but `start` prints no such line today, and on Windows the `config` command is not built yet.
>
> Skip this test: go on to [04. Enable And Disable](../04-enable-and-disable/README.md).

> [!SETUP]
>
> [Stopped Default Agent](../common/setup/stopped-default-agent.md)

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

> [!CAUTION]
>
> **Not testable yet.**
>
> This is the step that can't pass: the definition of `start` in PLAN.md requires a second line, on standard error, ``note: ssh won't find this agent yet; run `sshepherd config` ``, whenever neither the OS's own lookup, `SSH_AUTH_SOCK` nor an `IdentityAgent` line points `ssh` at the agent.
>
> sshepherd does not print it yet.

```powershell shell-windows
sshepherd start
```

> [!NOTE]
>
> The box below shows what sshepherd prints today.
>
> It has no `note:` line.

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

> [!TEARDOWN]
>
> [Stopped Default Agent](../common/teardown/stopped-default-agent.md)

> [!NEXT]
>
> [04. Enable And Disable](../04-enable-and-disable/README.md)
