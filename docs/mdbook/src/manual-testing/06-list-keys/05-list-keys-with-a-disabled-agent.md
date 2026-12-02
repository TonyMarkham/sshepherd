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

> [!EXPECTED]
>
> The test key's row: `not in agent`, two spaces, the fingerprint step 2 of the setup printed, `sshepherd test ld (ssh-ed25519)`, two spaces, and the path of `sshepherd-test-ld` in your `.ssh` folder.
>
> Last, one line: ``the SSH agent is disabled; run `sshepherd enable --elevate` first``, followed by one code location in square brackets.

### 2. Check the disabled error is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the disabled error should not show.

```powershell shell-windows
sshepherd keys list 2>$null
```

> [!EXPECTED]
>
> The same rows as step 1, the test key's row among them, and no error line.

> [!TEARDOWN]
>
> [T08. Disabled Stopped Agent And Key LD](../common/teardown/T08-disabled-stopped-agent-and-key-ld.md)

> [!NEXT]
>
> [07. Generate Keys](../07-generate-keys/README.md)
