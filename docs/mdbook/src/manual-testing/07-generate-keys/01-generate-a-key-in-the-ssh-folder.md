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

```text expected-result
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tony\.ssh\sshepherd-test-g
Your public key has been saved in C:\Users\tony\.ssh\sshepherd-test-g.pub
The key fingerprint is:
SHA256:d+kqd4iwCRV47NmuuL5VTNs7a8505kCqhsqc9RP8P44 sshepherd test g
The key's randomart image is:
+--[ED25519 256]--+
|     o           |
|    . +          |
|     o +.        |
|      +o.o   .   |
|     o .S + o    |
|    . +..+ +     |
|    .+.B..=.+    |
| o ooo*.++=O.    |
|  =o++o.EBBo.    |
+----[SHA256]-----+
created SHA256:d+kqd4iwCRV47NmuuL5VTNs7a8505kCqhsqc9RP8P44 sshepherd test g (ssh-ed25519)
  private key, keep it secret: C:\Users\tony\.ssh\sshepherd-test-g
  public key, give it to servers and sites such as GitHub: C:\Users\tony\.ssh\sshepherd-test-g.pub
  next: run `sshepherd keys add C:\Users\tony\.ssh\sshepherd-test-g`
```

### 2. Confirm with Windows that the file holds that key

> [!WHY]
>
> This checks the public key file holds the key sshepherd reported.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-g.pub"
```

```text expected-result
256 SHA256:d+kqd4iwCRV47NmuuL5VTNs7a8505kCqhsqc9RP8P44 sshepherd test g (ED25519)
```

### 3. Confirm the private key's permissions

> [!WHY]
>
> `ssh` refuses a private key that other users can read.

```powershell shell-windows
icacls "$HOME\.ssh\sshepherd-test-g"
```

```text expected-result
256 SHA256:d+kqd4iwCRV47NmuuL5VTNs7a8505kCqhsqc9RP8P44 sshepherd test g (ED25519)
PS D:\git\sshepherd> icacls "$HOME\.ssh\sshepherd-test-g"
C:\Users\tony\.ssh\sshepherd-test-g BUILTIN\Administrators:(F)
                                    NT AUTHORITY\SYSTEM:(F)
                                    DESKTOP-NEW\tony:(M)

Successfully processed 1 files; Failed processing 0 files
```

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

```text expected-result
not in agent  SHA256:d+kqd4iwCRV47NmuuL5VTNs7a8505kCqhsqc9RP8P44 sshepherd test g (ssh-ed25519)  C:\Users\tony\.ssh\sshepherd-test-g
```

### 5. Confirm with Windows that the key was not added

> [!WHY]
>
> This checks that `keys generate` left the agent's keys alone.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result
The agent has no identities.
```

> [!TEARDOWN]
>
> [T09. Recorded Agent Keys And Free Name G](../common/teardown/T09-recorded-agent-keys-and-free-name-g.md)

> [!NEXT]
>
> [02. Generate A Key With A Passphrase](02-generate-a-key-with-a-passphrase.md)
