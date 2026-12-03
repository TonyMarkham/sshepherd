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

```text expected-result
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tony\.ssh\sshepherd-test-b
Your public key has been saved in C:\Users\tony\.ssh\sshepherd-test-b.pub
The key fingerprint is:
SHA256:Qm4vT7cXzR2hLp9sKw1yNd5eFj8uBa3oGi6tHq0rVxE sshepherd test b
The key's randomart image is:
+--[ED25519 256]--+
|        .o+*=.   |
|       . +=Bo.   |
|        o.*+=    |
|       . +o*.o   |
|        S o.B o  |
|         . =.* . |
|          o.E.o  |
|         ..o+o.  |
|          .oo.   |
+----[SHA256]-----+
created SHA256:Qm4vT7cXzR2hLp9sKw1yNd5eFj8uBa3oGi6tHq0rVxE sshepherd test b (ssh-ed25519)
  private key, keep it secret: C:\Users\tony\.ssh\sshepherd-test-b
  public key, give it to servers and sites such as GitHub: C:\Users\tony\.ssh\sshepherd-test-b.pub
  next: run `sshepherd keys add C:\Users\tony\.ssh\sshepherd-test-b`
Enter passphrase for C:\Users\tony\.ssh\sshepherd-test-b:
Identity added: C:\Users\tony\.ssh\sshepherd-test-b (sshepherd test b)
added SHA256:Qm4vT7cXzR2hLp9sKw1yNd5eFj8uBa3oGi6tHq0rVxE sshepherd test b (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it
```

### 2. Check both key files exist

> [!WHY]
>
> This checks the key was made.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-b", "$HOME\.ssh\sshepherd-test-b.pub"
```

```text expected-result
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

```text expected-result
256 SHA256:Qm4vT7cXzR2hLp9sKw1yNd5eFj8uBa3oGi6tHq0rVxE sshepherd test b (ED25519)
```

### 4. Confirm with Windows that the agent holds the new key

> [!WHY]
>
> This checks the key was added to the agent.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result
256 SHA256:Qm4vT7cXzR2hLp9sKw1yNd5eFj8uBa3oGi6tHq0rVxE sshepherd test b (ED25519)
```

> [!TEARDOWN]
>
> [T30. Recorded Agent Keys And Free Name B](../common/teardown/T30-recorded-agent-keys-and-free-name-b.md)

> [!NEXT]
>
> [02. Keep A Key That Was Not Added](02-keep-a-key-that-was-not-added.md)
