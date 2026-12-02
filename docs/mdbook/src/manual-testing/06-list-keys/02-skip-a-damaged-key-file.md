# 02. Skip A Damaged Key File

> [!PURPOSE]
>
> `sshepherd keys list` reports a `.pub` file in your `.ssh` folder that is not an OpenSSH public key on standard error, after the table, and still shows the other keys.

> [!SETUP]
>
> [S08. Key K And A Damaged Key File](../common/setup/S08-key-k-and-a-damaged-key-file.md)

### 1. List the keys

> [!WHY]
>
> This checks that the damaged file is reported after the table, and that the table still shows the good key.

```powershell shell-windows
sshepherd keys list
```

> [!NOTE]
>
> Your own keys' rows print too: a row for each of your own `.pub` files in `.ssh`, sorted by path with the test key's row, then a row for each key the agent holds that no file there matches.
>
> If the agent holds no keys, a `note:` line follows the `skipped` line, which [03. Note An Agent With No Keys](03-note-an-agent-with-no-keys.md) covers.

> [!EXPECTED]
>
> A row for the test key: `not in agent`, two spaces, the fingerprint step 2 of the setup printed, `sshepherd test k (ssh-ed25519)`, two spaces, and the path of `sshepherd-test-k` in your `.ssh` folder.
>
> There is no row for `sshepherd-test-bad.pub`.
>
> After all the rows, one line: `skipped`, the path of `sshepherd-test-bad.pub` in your `.ssh` folder, `: it is not an OpenSSH public key file`, and one code location in square brackets.

### 2. Check the skipped line is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the `skipped` line should not show.

```powershell shell-windows
sshepherd keys list 2>$null
```

> [!EXPECTED]
>
> The same rows as step 1, the test key's row among them, and no `skipped` line.

> [!TEARDOWN]
>
> [T05. Key K And A Damaged Key File](../common/teardown/T05-key-k-and-a-damaged-key-file.md)

> [!NEXT]
>
> [03. Note An Agent With No Keys](03-note-an-agent-with-no-keys.md)
