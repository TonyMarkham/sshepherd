# 08. Remove Every Key

> [!PURPOSE]
>
> `sshepherd keys remove --all` takes every key out of the agent and says so, with the note that on Windows the keys won't come back when the agent restarts.

> [!SETUP]
>
> [S45. Recorded Agent Key Files And Added Key RA](../common/setup/S45-recorded-agent-key-files-and-added-key-ra.md)

### 1. Remove every key

> [!WHY]
>
> This checks `--all` empties the agent.

> [!CAUTION]
>
> This takes your own keys out of the agent too, so `ssh` and `git` cannot use them until the teardown adds them back.
>
> On Windows the removal is permanent: the keys do not come back when the agent restarts.

```powershell shell-windows
sshepherd keys remove --all
```

```text expected-result __unverified__
removed every key from the SSH agent; it won't come back when the agent restarts
```

### 2. Confirm with Windows that the agent is empty

> [!WHY]
>
> This checks every key really left the agent.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result __unverified__
The agent has no identities.
```

### 3. Confirm the key files are untouched

> [!WHY]
>
> `keys remove` must leave the key files alone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-ra", "$HOME\.ssh\sshepherd-test-ra.pub"
```

```text expected-result __unverified__
True
True
```

> [!TEARDOWN]
>
> [T40. Recorded Agent Key Files And Added Key RA](../common/teardown/T40-recorded-agent-key-files-and-added-key-ra.md)

> [!NEXT]
>
> [09. Remove Every Key From An Empty Agent](09-remove-every-key-from-an-empty-agent.md)
