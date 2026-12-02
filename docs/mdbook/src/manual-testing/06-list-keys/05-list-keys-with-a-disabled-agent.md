# 05. List Keys With A Disabled Agent

> [!PURPOSE]
>
> `sshepherd keys list`, while the agent is stopped and disabled, still lists the key files in your `.ssh` folder, and gives the error that names `sshepherd enable --elevate` on standard error after them.

> [!SETUP]
>
> [S11. Disabled Stopped Agent And Key LD](../common/setup/S11-disabled-stopped-agent-and-key-ld.md)

### 1. List the keys

> [!WHY]
>
> This checks that the key files are still listed, with the disabled error after them.

```powershell shell-windows
sshepherd keys list
```

> [!NOTE]
>
> Each of your own `.pub` files in `.ssh` also prints a row starting `not in agent`, sorted by path with the test key's row.
>
> If one of your own `.pub` files cannot be read, a `skipped …` line for it comes after the rows.

```text expected-result
not in agent  SHA256:K2a7F/W1yJ+Vfa5YKk4Z3llK4hXrQXZTFvCJSBdkgpM sshepherd test ld (ssh-ed25519)  C:\Users\tony\.ssh\sshepherd-test-ld
the SSH agent is disabled; run `sshepherd enable --elevate` first [crates\cli\src\commands\keys_command.rs:537:18]
```

### 2. Check the disabled error is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the disabled error should not show.

```powershell shell-windows
sshepherd keys list 2>$null
```

```text expected-result
not in agent  SHA256:K2a7F/W1yJ+Vfa5YKk4Z3llK4hXrQXZTFvCJSBdkgpM sshepherd test ld (ssh-ed25519)  C:\Users\tony\.ssh\sshepherd-test-ld
```

> [!TEARDOWN]
>
> [T08. Disabled Stopped Agent And Key LD](../common/teardown/T08-disabled-stopped-agent-and-key-ld.md)

> [!NEXT]
>
> [07. Generate Keys](../07-generate-keys/README.md)
