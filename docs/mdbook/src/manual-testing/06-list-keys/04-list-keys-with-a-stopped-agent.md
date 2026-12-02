# 04. List Keys With A Stopped Agent

> [!PURPOSE]
>
> `sshepherd keys list`, while the agent is stopped, still lists the key files in your `.ssh` folder, and gives the error that names `sshepherd start` on standard error after them.

> [!SETUP]
>
> [S10. Stopped Agent And Key LS](../common/setup/S10-stopped-agent-and-key-ls.md)

### 1. List the keys

> [!WHY]
>
> This checks that the key files are still listed, with the stopped error after them.

```powershell shell-windows
sshepherd keys list
```

> [!NOTE]
>
> Each of your own `.pub` files in `.ssh` also prints a row starting `not in agent`, sorted by path with the test key's row.
>
> If one of your own `.pub` files cannot be read, a `skipped …` line for it comes after the rows.

```powershell shell-windows
not in agent  SHA256:O+Q5IPlbDcnFjj9K0ZqhQSL4V+YEosKU57869V6+lyg sshepherd test ls (ssh-ed25519)  C:\Users\tony\.ssh\sshepherd-test-ls
the SSH agent is stopped; run `sshepherd start` first [crates\cli\src\commands\keys_command.rs:538:53]
```

### 2. Check the stopped error is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the stopped error should not show.

```powershell shell-windows
sshepherd keys list 2>$null
```

```powershell shell-windows
not in agent  SHA256:O+Q5IPlbDcnFjj9K0ZqhQSL4V+YEosKU57869V6+lyg sshepherd test ls (ssh-ed25519)  C:\Users\tony\.ssh\sshepherd-test-ls
```

> [!TEARDOWN]
>
> [T07. Stopped Agent And Key LS](../common/teardown/T07-stopped-agent-and-key-ls.md)

> [!NEXT]
>
> [05. List Keys With A Disabled Agent](05-list-keys-with-a-disabled-agent.md)
