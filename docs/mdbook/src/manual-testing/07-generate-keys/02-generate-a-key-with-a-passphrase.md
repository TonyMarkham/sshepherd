# 02. Generate A Key With A Passphrase

> [!PURPOSE]
>
> The passphrase you type at `ssh-keygen`'s prompts, when `sshepherd keys generate` runs it, protects the new private key.

> [!SETUP]
>
> [S13. Free Name P](../common/setup/S13-free-name-p.md)

### 1. Generate the key with a passphrase

> [!WHY]
>
> This makes a key with a passphrase typed at `ssh-keygen`'s prompts.

> [!NOTE]
>
> Run this in your test console, which you type into: `ssh-keygen` asks for the new key's passphrase there.
>
> Choose a passphrase you will remember for the next steps, type it at `ssh-keygen`'s first prompt, and the same again at its second.
>
> What you type at the two passphrase prompts does not show.

```powershell shell-windows
sshepherd keys generate sshepherd-test-p --comment "sshepherd test p"
```

> [!EXPECTED]
>
> `ssh-keygen` prints `Generating public/private ed25519 key pair.`, `Enter passphrase (empty for no passphrase):` and `Enter same passphrase again:`.
>
> Then `Your identification has been saved in` and the path of `sshepherd-test-p` in your `.ssh` folder, `Your public key has been saved in` and the same path with `.pub` added, `The key fingerprint is:`, then the fingerprint starting `SHA256:` and `sshepherd test p`, `The key's randomart image is:`, and an 11-line randomart picture, different for every key.
>
> Then sshepherd prints four lines.
>
> `created`, the same fingerprint, then `sshepherd test p (ssh-ed25519)`.
>
> Two spaces, `private key, keep it secret:` and the path of `sshepherd-test-p` in your `.ssh` folder.
>
> Two spaces, `public key, give it to servers and sites such as GitHub:` and the same path with `.pub` added.
>
> Two spaces, `next: run`, then, in backticks, `sshepherd keys add` and the private key's path.

### 2. Check the private key cannot be read without the passphrase

> [!WHY]
>
> An empty passphrase must not open a key made with one.

> [!NOTE]
>
> This asks Windows' `ssh-keygen` to read the private key with an empty passphrase.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -y -P '' -f "$HOME\.ssh\sshepherd-test-p"
```

> [!EXPECTED]
>
> One line: `Load key "`, the path of `sshepherd-test-p` in your `.ssh` folder, then `": incorrect passphrase supplied to decrypt private key`.
>
> No key is printed.

### 3. Check the private key can be read with the passphrase

> [!WHY]
>
> The passphrase from step 1 must open the key.

> [!NOTE]
>
> `ssh-keygen` asks `Enter passphrase:`: type the passphrase from step 1 there, and press Enter.
>
> What you type at the prompt does not show.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -y -f "$HOME\.ssh\sshepherd-test-p"
```

> [!EXPECTED]
>
> `Enter passphrase:`, then one line: `ssh-ed25519`, a space, the key's text, which is different for every key, a space and `sshepherd test p`.
>
> Note the key it prints: the next step compares it with the public key file.

### 4. Compare with the public key file

> [!WHY]
>
> This checks the key the passphrase opened is the one in the `.pub` file.

```powershell shell-windows
Get-Content "$HOME\.ssh\sshepherd-test-p.pub"
```

> [!EXPECTED]
>
> One line whose first two fields, `ssh-ed25519` and the text after it, are the same as in the key step 3 printed.

> [!TEARDOWN]
>
> [T10. Free Name P](../common/teardown/T10-free-name-p.md)

> [!NEXT]
>
> [03. Generate An ECDSA Key](03-generate-an-ecdsa-key.md)
