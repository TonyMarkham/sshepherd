# 01. Generate A Key In The .ssh Folder

> [!PURPOSE]
>
> `sshepherd keys generate`, with a plain name and a `--comment`, makes an Ed25519 key pair in your `.ssh` folder, says the new key, both file paths, which one to keep secret and which to give to servers, and the command that adds it, and does not add it to the agent.

> [!SETUP]
>
> [S12. Recorded Agent Keys And Free Name G](../common/setup/S12-recorded-agent-keys-and-free-name-g.md)

### 1. Generate the key

> [!WHY]
>
> This checks what `keys generate` makes from a plain name, and what it says.

> [!NOTE]
>
> Run this in your test console, which you type into: `ssh-keygen` asks for the new key's passphrase there.
>
> Press Enter without typing at both of `ssh-keygen`'s passphrase prompts, so the key has no passphrase.

```powershell shell-windows
sshepherd keys generate sshepherd-test-g --comment "sshepherd test g"
```

> [!EXPECTED]
>
> `ssh-keygen` prints `Generating public/private ed25519 key pair.`, `Enter passphrase (empty for no passphrase):` and `Enter same passphrase again:`.
>
> Then `Your identification has been saved in` and the path of `sshepherd-test-g` in your `.ssh` folder, `Your public key has been saved in` and the same path with `.pub` added, `The key fingerprint is:`, then the fingerprint starting `SHA256:` and `sshepherd test g`, `The key's randomart image is:`, and an 11-line randomart picture, different for every key.
>
> Then sshepherd prints four lines.
>
> `created`, the same fingerprint, then `sshepherd test g (ssh-ed25519)`.
>
> Two spaces, `private key, keep it secret:` and the path of `sshepherd-test-g` in your `.ssh` folder.
>
> Two spaces, `public key, give it to servers and sites such as GitHub:` and the same path with `.pub` added.
>
> Two spaces, `next: run`, then, in backticks, `sshepherd keys add` and the private key's path.
>
> The fingerprint is different for every new key: note it, because later steps look for it.

### 2. Confirm with Windows that the file holds that key

> [!WHY]
>
> This checks the public key file holds the key sshepherd reported.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-g.pub"
```

> [!EXPECTED]
>
> One line: `256`, the fingerprint sshepherd printed in step 1, `sshepherd test g` and `(ED25519)`.

### 3. Confirm the private key's permissions

> [!WHY]
>
> `ssh` refuses a private key that other users can read.

```powershell shell-windows
icacls "$HOME\.ssh\sshepherd-test-g"
```

> [!EXPECTED]
>
> Three entries after the path of `sshepherd-test-g` in your `.ssh` folder, each ending `:(F)`: your own account, `NT AUTHORITY\SYSTEM` and `BUILTIN\Administrators`.
>
> No other user or group, such as `Users` or `Everyone`, has access.
>
> Then a blank line and `Successfully processed 1 files; Failed processing 0 files`.

### 4. Check keys list shows the key not in the agent

> [!WHY]
>
> This checks that `keys list` sees the new file and that the agent does not hold it.

> [!NOTE]
>
> `2>$null` hides any note `keys list` adds on standard error, such as the one it gives when the agent holds no keys, so only the test key's row shows.

```powershell shell-windows
sshepherd keys list 2>$null | Select-String 'sshepherd-test-g'
```

> [!EXPECTED]
>
> One row: `not in agent`, two spaces, the fingerprint from step 1, `sshepherd test g (ssh-ed25519)`, two spaces, and the path of `sshepherd-test-g` in your `.ssh` folder.

### 5. Confirm with Windows that the key was not added

> [!WHY]
>
> This checks that `keys generate` left the agent's keys alone.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines step 2 of the setup recorded, with `sshepherd test g` not among them.

> [!TEARDOWN]
>
> [T09. Recorded Agent Keys And Free Name G](../common/teardown/T09-recorded-agent-keys-and-free-name-g.md)

> [!NEXT]
>
> [02. Generate A Key With A Passphrase](02-generate-a-key-with-a-passphrase.md)
