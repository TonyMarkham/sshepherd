# 01. Make And Add A Key

> [!PURPOSE]
>
> `sshepherd keys add-new` makes a new key pair with Windows' own `ssh-keygen`, which asks for the passphrase twice, prints what `keys generate` prints, then adds the key with Windows' own `ssh-add`, which asks for the passphrase once more, and prints what `keys add` prints.

> [!SETUP]
>
> [S35. Recorded Agent Keys And Free Name B](../common/setup/S35-recorded-agent-keys-and-free-name-b.md)

### 1. Make and add a key with a passphrase

> [!WHY]
>
> This checks both halves of `keys add-new`, in order.

> [!NOTE]
>
> Run this in your test console, which you type into: you type the passphrase three times.
>
> When `ssh-keygen` asks for a passphrase, type `sshepherd-test-passphrase` and press Enter, then type it again when it asks to confirm.
>
> When `ssh-add` then asks for the passphrase for `sshepherd-test-b` in your `.ssh` folder, type it a third time.
>
> What you type at the three prompts is never shown.

```powershell shell-windows
sshepherd keys add-new sshepherd-test-b --comment "sshepherd test b"
```

> [!EXPECTED]
>
> `ssh-keygen` prints `Generating public/private ed25519 key pair.`, `Enter passphrase (empty for no passphrase):` and `Enter same passphrase again:`.
>
> Then `Your identification has been saved in` and the path of `sshepherd-test-b` in your `.ssh` folder, `Your public key has been saved in` and the same path with `.pub` added, `The key fingerprint is:`, then the fingerprint starting `SHA256:` and `sshepherd test b`, `The key's randomart image is:`, and an 11-line randomart picture, different for every key.
>
> Then sshepherd prints what `keys generate` prints.
>
> `created`, the same fingerprint, `sshepherd test b`, then `(ssh-ed25519)`.
>
> Two spaces, `private key, keep it secret:` and the path of `sshepherd-test-b` in your `.ssh` folder.
>
> Two spaces, `public key, give it to servers and sites such as GitHub:` and the same path with `.pub` added.
>
> Two spaces, `next: run`, then, in backticks, `sshepherd keys add` and the private key's path.
>
> Then `ssh-add` asks `Enter passphrase for`, the path of `sshepherd-test-b`, and `:`.
>
> Then `Identity added:`, the path of `sshepherd-test-b`, and `(sshepherd test b)`.
>
> ``added``, the fingerprint from the `created` line, then ``sshepherd test b (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it``.
>
> The fingerprint is different for every new key: note it, because steps 3 and 4 look for it.

### 2. Check both key files exist

> [!WHY]
>
> This checks the key was made.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-b", "$HOME\.ssh\sshepherd-test-b.pub"
```

```text expected-result __unverified__
True
True
```

### 3. Confirm with Windows that the public key file holds the new key

> [!WHY]
>
> This checks the file holds the key sshepherd reported.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-b.pub"
```

> [!EXPECTED]
>
> One line: `256`, the fingerprint you noted in step 1, `sshepherd test b` and `(ED25519)`.

### 4. Confirm with Windows that the agent holds the new key

> [!WHY]
>
> This checks the key was added to the agent.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> Every key line step 2 of the setup recorded, plus one more line, the same line step 3 printed.
>
> If the setup recorded `The agent has no identities.`, that new line is the only output.

> [!TEARDOWN]
>
> [T30. Recorded Agent Keys And Free Name B](../common/teardown/T30-recorded-agent-keys-and-free-name-b.md)

> [!NEXT]
>
> [02. Keep A Key That Was Not Added](02-keep-a-key-that-was-not-added.md)
