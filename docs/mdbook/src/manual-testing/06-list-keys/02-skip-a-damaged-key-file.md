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

```text expected-result
not in agent  SHA256:mm8sjXj9L/rBcUWr6FmHTyRvDL77v6+2ZJYLbLqlpfc sshepherd test k (ssh-ed25519)  C:\Users\tony\.ssh\sshepherd-test-k
skipped C:\Users\tony\.ssh\sshepherd-test-bad.pub: it is not an OpenSSH public key file [crates\core\src\keys\public_key_file.rs:97:28]
note: the SSH agent lists no keys; if it's locked, `sshepherd keys unlock` unlocks it
```

### 2. Check the skipped line is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the `skipped` line should not show.

```powershell shell-windows
sshepherd keys list 2>$null
```

```text expected-result
not in agent  SHA256:mm8sjXj9L/rBcUWr6FmHTyRvDL77v6+2ZJYLbLqlpfc sshepherd test k (ssh-ed25519)  C:\Users\tony\.ssh\sshepherd-test-k
```

> [!TEARDOWN]
>
> [T05. Key K And A Damaged Key File](../common/teardown/T05-key-k-and-a-damaged-key-file.md)

> [!NEXT]
>
> [03. Note An Agent With No Keys](03-note-an-agent-with-no-keys.md)
