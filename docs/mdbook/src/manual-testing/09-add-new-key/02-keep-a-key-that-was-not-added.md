# 02. Keep A Key That Was Not Added

> [!PURPOSE]
>
> When `sshepherd keys add-new` makes a key but `ssh-add` fails to add it, the key stays on disk, and the error says it was made but not added, gives the reason, gives the `sshepherd keys add` command that adds it, and ends with one code location.

> [!CAUTION]
>
> **Step 2 can't pass yet.**
>
> The rules for every feature in PLAN.md allow an error one code location, at its end.
>
> Today the reason inside this error is sshepherd's own `ssh-add` error, with its own code location, so the line has two: one in the middle and one at the end.
>
> Do step 2 anyway, because it ends the `keys add-new` that step 1 starts, and the steps after it need that.
>
> Its box shows what sshepherd prints today, so record step 2 as failed even when your output matches the box.

> [!SETUP]
>
> [S36. Recorded Agent Keys And Free Name C](../common/setup/S36-recorded-agent-keys-and-free-name-c.md)

### 1. Make a key, and give its passphrase to ssh-keygen

> [!WHY]
>
> This makes the key, and leaves `ssh-add`'s prompt for step 2 to fail.

> [!NOTE]
>
> Run this in your test console, which you type into.
>
> When `ssh-keygen` asks for a passphrase, type `sshepherd-test-passphrase` and press Enter, then type it again when it asks to confirm; what you type is not shown.

> [!WARNING]
>
> Then `ssh-add` asks for the passphrase for `sshepherd-test-c` in your `.ssh` folder: do not type anything there, and do not press Enter yet, because answering it spoils the test.
>
> Step 2 says what to do at that prompt.

```powershell shell-windows
sshepherd keys add-new sshepherd-test-c
```

> [!NOTE]
>
> With no `--comment`, the comment is `ssh-keygen`'s default, expected to be your user and computer name.

> [!EXPECTED]
>
> `ssh-keygen` prints `Generating public/private ed25519 key pair.`, `Enter passphrase (empty for no passphrase):` and `Enter same passphrase again:`.
>
> Then `Your identification has been saved in` and the path of `sshepherd-test-c` in your `.ssh` folder, `Your public key has been saved in` and the same path with `.pub` added, `The key fingerprint is:`, then the fingerprint starting `SHA256:` and the default comment, `The key's randomart image is:`, and an 11-line randomart picture, different for every key.
>
> Then sshepherd prints what `keys generate` prints.
>
> `created`, the same fingerprint, the default comment, then `(ssh-ed25519)`.
>
> Two spaces, `private key, keep it secret:` and the path of `sshepherd-test-c` in your `.ssh` folder.
>
> Two spaces, `public key, give it to servers and sites such as GitHub:` and the same path with `.pub` added.
>
> Two spaces, `next: run`, then, in backticks, `sshepherd keys add` and the private key's path.
>
> Then `ssh-add` asks `Enter passphrase for`, the path of `sshepherd-test-c`, and `:`.
>
> The fingerprint is different for every new key: note it, because steps 4 and 5 look for it.

### 2. Give up when ssh-add asks

> [!WHY]
>
> This checks the error `keys add-new` gives when adding fails.

> [!CAUTION]
>
> This step can't pass yet.
>
> To pass, its error would end with exactly one code location in square brackets.
>
> Today the line has two: one in the middle, after `tries again`, from the `ssh-add` error inside it, and one at the end.
>
> Do it anyway: steps 3 and 4 need `keys add-new` to have ended.

> [!NOTE]
>
> At `ssh-add`'s prompt for `sshepherd-test-c`, press Enter without typing anything.
>
> This is what sshepherd prints today, not what the definition requires.

> [!EXPECTED]
>
> One line on standard error, in which each path is that of `sshepherd-test-c` in your `.ssh` folder:
>
> `the new key at`, the path, ` was made but not added to the SSH agent: ssh-add stopped with exit code: 1; its message above says why, and `, then, in backticks, `sshepherd keys add` and the path, then ` tries again`;
>
> then a code location in square brackets, worked out from today's source as `[crates\cli\src\commands\keys_command.rs:246:17]`, whose line and column change with the code;
>
> then `; `, in backticks `sshepherd keys add` and the path, ` adds it`, and one more code location in square brackets.

### 3. Check the key stayed on disk

> [!WHY]
>
> A key that could not be added must not be lost.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-c", "$HOME\.ssh\sshepherd-test-c.pub"
```

```text expected-result __unverified__
True
True
```

### 4. Check the agent does not hold the key

> [!WHY]
>
> This checks the failed add left the agent alone.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines step 2 of the setup recorded, with no line for the fingerprint you noted in step 1.

### 5. Add the key with the command the error gave

> [!WHY]
>
> This checks the command in the error adds the key.

> [!NOTE]
>
> When `ssh-add` asks for the passphrase, type `sshepherd-test-passphrase` and press Enter.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-c"
```

> [!EXPECTED]
>
> Three lines.
>
> `Enter passphrase for`, the path of `sshepherd-test-c` in your `.ssh` folder, and `:`.
>
> `Identity added:`, the same path, and the default comment in brackets.
>
> `added`, the fingerprint you noted in step 1, the default comment, then ``(ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it``.

> [!TEARDOWN]
>
> [T31. Recorded Agent Keys And Free Name C](../common/teardown/T31-recorded-agent-keys-and-free-name-c.md)

> [!NEXT]
>
> [03. Add New Refuses Without A Terminal](03-add-new-refuses-without-a-terminal.md)
