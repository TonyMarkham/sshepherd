# 05. Generate A Key With The Default Comment

> [!PURPOSE]
>
> `sshepherd keys generate` with no `--comment` leaves the comment to `ssh-keygen`, which uses your user and computer name.

> [!SETUP]
>
> [S16. Free Name DC](../common/setup/S16-free-name-dc.md)

### 1. Generate a key with no `--comment`

> [!WHY]
>
> This checks which comment a key gets when none is given.

> [!NOTE]
>
> Run this in your test console, which you type into: `ssh-keygen` asks for the new key's passphrase there.
>
> Press Enter without typing at both of `ssh-keygen`'s passphrase prompts, so the key has no passphrase.

```powershell shell-windows
sshepherd keys generate sshepherd-test-dc
```

> [!NOTE]
>
> The default comment is `ssh-keygen`'s: your user name, `@`, and your computer name.
>
> The exact form of that default, such as its letter case, comes from Windows' `ssh-keygen`.

> [!EXPECTED]
>
> `ssh-keygen` prints `Generating public/private ed25519 key pair.`, `Enter passphrase (empty for no passphrase):` and `Enter same passphrase again:`.
>
> Then `Your identification has been saved in` and the path of `sshepherd-test-dc` in your `.ssh` folder, `Your public key has been saved in` and the same path with `.pub` added, `The key fingerprint is:`, then the fingerprint starting `SHA256:` and the default comment, `The key's randomart image is:`, and an 11-line randomart picture, different for every key.
>
> Then sshepherd prints four lines.
>
> `created`, the same fingerprint, the default comment, then `(ssh-ed25519)`.
>
> Two spaces, `private key, keep it secret:` and the path of `sshepherd-test-dc` in your `.ssh` folder.
>
> Two spaces, `public key, give it to servers and sites such as GitHub:` and the same path with `.pub` added.
>
> Two spaces, `next: run`, then, in backticks, `sshepherd keys add` and the private key's path.
>
> Note the fingerprint and the comment: steps 2 and 3 compare them.

### 2. Confirm with Windows that the file holds the default comment

> [!WHY]
>
> This checks the file holds the comment sshepherd reported.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-dc.pub"
```

> [!EXPECTED]
>
> One line: `256`, the fingerprint and the comment sshepherd printed in step 1, and `(ED25519)`.

### 3. Compare the comment with your user and computer name

> [!WHY]
>
> This checks the default comment names this user and computer.

```powershell shell-windows
"$env:USERNAME@$env:COMPUTERNAME"
```

> [!EXPECTED]
>
> Your user name, `@` and your computer name: the same user and computer as the comment in steps 1 and 2.

> [!TEARDOWN]
>
> [T13. Free Name DC](../common/teardown/T13-free-name-dc.md)

> [!NEXT]
>
> [06. Generate An RSA Key At A Full Path](06-generate-an-rsa-key-at-a-full-path.md)
