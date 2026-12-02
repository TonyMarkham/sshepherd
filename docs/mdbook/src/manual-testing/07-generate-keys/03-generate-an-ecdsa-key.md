# 03. Generate An ECDSA Key

> [!PURPOSE]
>
> `sshepherd keys generate --type ecdsa` makes an ECDSA key, rather than the default Ed25519, and shows its type as `ecdsa-sha2-nistp256`.

> [!SETUP]
>
> [S14. Free Name E](../common/setup/S14-free-name-e.md)

### 1. Generate an ECDSA key

> [!WHY]
>
> This checks the type `--type ecdsa` makes, and how sshepherd shows it.

> [!NOTE]
>
> Run this in your test console, which you type into: `ssh-keygen` asks for the new key's passphrase there.
>
> Press Enter without typing at both of `ssh-keygen`'s passphrase prompts, so the key has no passphrase.

```powershell shell-windows
sshepherd keys generate sshepherd-test-e --type ecdsa --comment "sshepherd test e"
```

> [!NOTE]
>
> The type in brackets at the end of sshepherd's first line is `(ecdsa-sha2-nistp256)`, not `(ssh-ed25519)`.

> [!EXPECTED]
>
> `ssh-keygen` prints `Generating public/private ecdsa key pair.`, `Enter passphrase (empty for no passphrase):` and `Enter same passphrase again:`.
>
> Then `Your identification has been saved in` and the path of `sshepherd-test-e` in your `.ssh` folder, `Your public key has been saved in` and the same path with `.pub` added, `The key fingerprint is:`, then the fingerprint starting `SHA256:` and `sshepherd test e`, `The key's randomart image is:`, and an 11-line randomart picture, different for every key.
>
> Then sshepherd prints four lines.
>
> `created`, the same fingerprint, then `sshepherd test e (ecdsa-sha2-nistp256)`.
>
> Two spaces, `private key, keep it secret:` and the path of `sshepherd-test-e` in your `.ssh` folder.
>
> Two spaces, `public key, give it to servers and sites such as GitHub:` and the same path with `.pub` added.
>
> Two spaces, `next: run`, then, in backticks, `sshepherd keys add` and the private key's path.
>
> The fingerprint is different for every new key: note it, because later steps look for it.

### 2. Confirm with Windows that the file holds an ECDSA key

> [!WHY]
>
> This checks the file holds an ECDSA key, as sshepherd reported.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-e.pub"
```

> [!EXPECTED]
>
> One line: `256`, the fingerprint sshepherd printed in step 1, `sshepherd test e` and `(ECDSA)`.

> [!TEARDOWN]
>
> [T11. Free Name E](../common/teardown/T11-free-name-e.md)

> [!NEXT]
>
> [04. Generate A Key With An Empty Comment](04-generate-a-key-with-an-empty-comment.md)
