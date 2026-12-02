# 06. Generate An RSA Key At A Full Path

> [!PURPOSE]
>
> `sshepherd keys generate`, given a full path rather than a plain name, writes the key pair exactly at that path, not in your `.ssh` folder.

> [!SETUP]
>
> [S17. Free Name R](../common/setup/S17-free-name-r.md)

### 1. Generate an RSA key at a full path

> [!WHY]
>
> This checks where `keys generate` puts the files when given a full path; `--type rsa` and the `--comment` are passed too, but only where the files go is checked.

> [!NOTE]
>
> Run this in your test console, which you type into: `ssh-keygen` asks for the new key's passphrase there.
>
> Press Enter without typing at both of `ssh-keygen`'s passphrase prompts, so the key has no passphrase.
>
> Making an RSA key can take a few seconds, before the first prompt appears.

```powershell shell-windows
sshepherd keys generate "$env:TEMP\sshepherd-test-r" --type rsa --comment "sshepherd test r"
```

> [!NOTE]
>
> Both paths in sshepherd's lines are in your temporary folder, exactly where the command named, and neither is in `.ssh`.

> [!EXPECTED]
>
> `ssh-keygen` prints `Generating public/private rsa key pair.`, `Enter passphrase (empty for no passphrase):` and `Enter same passphrase again:`.
>
> Then `Your identification has been saved in` and the path of `sshepherd-test-r` in your temporary folder, `Your public key has been saved in` and the same path with `.pub` added, `The key fingerprint is:`, then the fingerprint starting `SHA256:` and `sshepherd test r`, `The key's randomart image is:`, and an 11-line randomart picture, different for every key.
>
> Then sshepherd prints four lines.
>
> `created`, the same fingerprint, then `sshepherd test r (ssh-rsa)`.
>
> Two spaces, `private key, keep it secret:` and the path of `sshepherd-test-r` in your temporary folder.
>
> Two spaces, `public key, give it to servers and sites such as GitHub:` and the same path with `.pub` added.
>
> Two spaces, `next: run`, then, in backticks, `sshepherd keys add` and the private key's path.
>
> The fingerprint is different for every new key: note it, because later steps look for it.

### 2. Check the files are at the path given and not in .ssh

> [!WHY]
>
> This checks the files went where the path said, and nowhere else.

```powershell shell-windows
Test-Path "$env:TEMP\sshepherd-test-r", "$env:TEMP\sshepherd-test-r.pub", "$HOME\.ssh\sshepherd-test-r", "$HOME\.ssh\sshepherd-test-r.pub"
```

```text expected-result __unverified__
True
True
False
False
```

### 3. Confirm with Windows that the file at that path holds the key

> [!WHY]
>
> This checks the file at the given path holds the key sshepherd reported.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$env:TEMP\sshepherd-test-r.pub"
```

> [!EXPECTED]
>
> One line: `3072`, the fingerprint sshepherd printed in step 1, `sshepherd test r` and `(RSA)`.

> [!TEARDOWN]
>
> [T14. Free Name R](../common/teardown/T14-free-name-r.md)

> [!NEXT]
>
> [07. Generate Without A Running Agent](07-generate-without-a-running-agent.md)
