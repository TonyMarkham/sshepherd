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

```text expected-result
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tony\.ssh\sshepherd-test-p
Your public key has been saved in C:\Users\tony\.ssh\sshepherd-test-p.pub
The key fingerprint is:
SHA256:KLUOk8qKVz81YZ1ALJTlX3J8V0av4fV688Ll3/S6pk0 sshepherd test p
The key's randomart image is:
+--[ED25519 256]--+
|     ..=o      .+|
|      o.o  .   .o|
|      ...o..+ o +|
|     o oo.o+ o =.|
|    = o.S..   o .|
| . ..=  o      ..|
|  o. ... .   .E+o|
|...   o      o+o*|
|o.     .    .o++*|
+----[SHA256]-----+
created SHA256:KLUOk8qKVz81YZ1ALJTlX3J8V0av4fV688Ll3/S6pk0 sshepherd test p (ssh-ed25519)
  private key, keep it secret: C:\Users\tony\.ssh\sshepherd-test-p
  public key, give it to servers and sites such as GitHub: C:\Users\tony\.ssh\sshepherd-test-p.pub
  next: run `sshepherd keys add C:\Users\tony\.ssh\sshepherd-test-p`
```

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

```text expected-result
Load key "C:\Users\tony\.ssh\sshepherd-test-p": incorrect passphrase supplied to decrypt private key
```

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

```text expected-result
Enter passphrase:
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIDtvAOvKW1V2Pua6aiSOXjsR6t9UP81qS2Lg4Qh+h70F sshepherd test p
```

### 4. Compare with the public key file

> [!WHY]
>
> This checks the key the passphrase opened is the one in the `.pub` file.

```powershell shell-windows
Get-Content "$HOME\.ssh\sshepherd-test-p.pub"
```

```text expected-result
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIDtvAOvKW1V2Pua6aiSOXjsR6t9UP81qS2Lg4Qh+h70F sshepherd test p
```

> [!TEARDOWN]
>
> [T10. Free Name P](../common/teardown/T10-free-name-p.md)

> [!NEXT]
>
> [03. Generate An ECDSA Key](03-generate-an-ecdsa-key.md)
