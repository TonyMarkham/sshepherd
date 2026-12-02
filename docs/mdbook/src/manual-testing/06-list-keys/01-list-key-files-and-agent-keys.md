# 01. List Key Files And Agent Keys

> [!PURPOSE]
>
> `sshepherd keys list` shows one row for each key file in your `.ssh` folder and one for each key the agent holds with no file there, matched by fingerprint, each marked `in agent` or `not in agent`, with the key's fingerprint, comment and type, then its file or `(no matching key file)`.

> [!SETUP]
>
> [S07. Keys L, M And O](../common/setup/S07-keys-l-m-and-o.md)

### 1. List the test keys' rows

> [!WHY]
>
> This checks each kind of row against the three test keys.

> [!NOTE]
>
> Each test key's comment starts with `sshepherd test`, so this shows only their rows, and `2>$null` hides anything on standard error, which step 4 checks.

```powershell shell-windows
sshepherd keys list 2>$null | Select-String 'sshepherd test'
```

> [!NOTE]
>
> The status is padded to the width of `not in agent`, so `in agent` is followed by six spaces and every fingerprint lines up.
>
> Two spaces separate the status from the key, and the key from its file.
>
> The rows for files come first, then the row for the key only the agent holds.

> [!EXPECTED]
>
> Three rows, in this order, each with the fingerprint step 3 of the setup printed for that key:
>
> `not in agent`, two spaces, the fingerprint, `sshepherd test l (ssh-ed25519)`, two spaces, and the path of `sshepherd-test-l` in your `.ssh` folder.
>
> `in agent`, six spaces, the fingerprint, `sshepherd test m (ssh-ed25519)`, two spaces, and the path of `sshepherd-test-m` in your `.ssh` folder.
>
> `in agent`, six spaces, the fingerprint, `sshepherd test o (ssh-ed25519)`, two spaces, and `(no matching key file)`.

### 2. List every key

> [!WHY]
>
> This shows the whole table, your own keys included, to compare with Windows in step 3.

```powershell shell-windows
sshepherd keys list
```

> [!EXPECTED]
>
> One row for each `.pub` file in your `.ssh` folder that can be read, showing its private key's path, or the `.pub` path when there is no private key beside it.
>
> Then one row for each key the agent holds that no file there matches.
>
> Keep this output: you compare it with the next step's.

### 3. Compare with the keys Windows lists

> [!WHY]
>
> This checks every `in agent` row against what the agent itself reports.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, the two added test keys among them.
>
> Every key it lists has an `in agent` row with the same fingerprint in step 2's table, and every other row there is `not in agent`.

### 4. Check nothing goes to standard error

> [!WHY]
>
> With a running agent that holds keys and readable key files, `keys list` has nothing to report.

> [!NOTE]
>
> This shows only what `keys list` prints on standard error.
>
> If one of your own `.pub` files in `.ssh` cannot be read, a `skipped …` line for it shows here, which [02. Skip A Damaged Key File](02-skip-a-damaged-key-file.md) covers.

```powershell shell-windows
sshepherd keys list 1>$null
```

```text expected-result __unverified__
```

> [!TEARDOWN]
>
> [T04. Keys L, M And O](../common/teardown/T04-keys-l-m-and-o.md)

> [!NEXT]
>
> [02. Skip A Damaged Key File](02-skip-a-damaged-key-file.md)
