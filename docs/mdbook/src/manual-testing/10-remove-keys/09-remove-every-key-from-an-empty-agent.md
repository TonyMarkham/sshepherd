# 09. Remove Every Key From An Empty Agent

> [!PURPOSE]
>
> `sshepherd keys remove --all` on an agent that holds no keys gives the same message, because the result asked for, an empty agent, already holds.

> [!SETUP]
>
> [S46. Emptied Agent With Recorded Key Files](../common/setup/S46-emptied-agent-with-recorded-key-files.md)

### 1. Remove every key from the empty agent

> [!WHY]
>
> This checks `--all` treats an empty agent as already done.

```powershell shell-windows
sshepherd keys remove --all
```

```text expected-result __unverified__
removed every key from the SSH agent; it won't come back when the agent restarts
```

### 2. Confirm with Windows that the agent is still empty

> [!WHY]
>
> This checks nothing was added or changed.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result __unverified__
The agent has no identities.
```

> [!TEARDOWN]
>
> [T41. Emptied Agent With Recorded Key Files](../common/teardown/T41-emptied-agent-with-recorded-key-files.md)

> [!NEXT]
>
> [11. Lock And Unlock](../11-lock-and-unlock/README.md)
