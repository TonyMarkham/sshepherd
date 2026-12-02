# 04. Generate A Key With An Empty Comment

> [!PURPOSE]
>
> `sshepherd keys generate --comment ""` makes a key with no comment, and shows it without one: the fingerprint, a single space, then the type in brackets.

> [!SETUP]
>
> [S15. Free Name Empty](../common/setup/S15-free-name-empty.md)

### 1. Generate a key with an empty comment

> [!WHY]
>
> This checks how `keys generate` shows a key with no comment.

> [!NOTE]
>
> Run this in your test console, which you type into: `ssh-keygen` asks for the new key's passphrase there.
>
> Press Enter without typing at both of `ssh-keygen`'s passphrase prompts, so the key has no passphrase.

```powershell shell-windows
sshepherd keys generate sshepherd-test-empty --comment ""
```

> [!EXPECTED]
>
> `ssh-keygen` prints `Generating public/private ed25519 key pair.`, `Enter passphrase (empty for no passphrase):` and `Enter same passphrase again:`.
>
> Then `Your identification has been saved in` and the path of `sshepherd-test-empty` in your `.ssh` folder, `Your public key has been saved in` and the same path with `.pub` added, `The key fingerprint is:`, then the fingerprint starting `SHA256:`, `The key's randomart image is:`, and an 11-line randomart picture, different for every key.
>
> Then sshepherd prints four lines.
>
> `created`, the same fingerprint, a single space, then `(ssh-ed25519)`, with no comment between them.
>
> Two spaces, `private key, keep it secret:` and the path of `sshepherd-test-empty` in your `.ssh` folder.
>
> Two spaces, `public key, give it to servers and sites such as GitHub:` and the same path with `.pub` added.
>
> Two spaces, `next: run`, then, in backticks, `sshepherd keys add` and the private key's path.
>
> The fingerprint is different for every new key: note it, because later steps look for it.

### 2. Confirm with Windows that the file holds a key with no comment

> [!WHY]
>
> This checks the file holds no comment, such as your user and computer name.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-empty.pub"
```

> [!NOTE]
>
> `ssh-keygen` may print `no comment` between the fingerprint and the type.

> [!EXPECTED]
>
> One line: `256`, the fingerprint sshepherd printed in step 1, then `(ED25519)` at the end, with no comment of yours, such as your user and computer name, between them.

> [!TEARDOWN]
>
> [T12. Free Name Empty](../common/teardown/T12-free-name-empty.md)

> [!NEXT]
>
> [05. Generate A Key With The Default Comment](05-generate-a-key-with-the-default-comment.md)
