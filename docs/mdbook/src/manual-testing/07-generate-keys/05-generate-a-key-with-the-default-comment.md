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

```text expected-result
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tony\.ssh\sshepherd-test-dc
Your public key has been saved in C:\Users\tony\.ssh\sshepherd-test-dc.pub
The key fingerprint is:
SHA256:mFDwrmfiqkTj0NZumTo4i4IkN8GJbst3lSftuiR+zX0 tony@DESKTOP-NEW
The key's randomart image is:
+--[ED25519 256]--+
|    ...          |
|     o           |
| o .. .          |
|..+. o o         |
|ooo.. + S        |
|==+. + + o       |
|*=..B.+.* .      |
|Bo.=.=o. + . E   |
|=++oo..oo   .    |
+----[SHA256]-----+
created SHA256:mFDwrmfiqkTj0NZumTo4i4IkN8GJbst3lSftuiR+zX0 tony@DESKTOP-NEW (ssh-ed25519)
  private key, keep it secret: C:\Users\tony\.ssh\sshepherd-test-dc
  public key, give it to servers and sites such as GitHub: C:\Users\tony\.ssh\sshepherd-test-dc.pub
  next: run `sshepherd keys add C:\Users\tony\.ssh\sshepherd-test-dc`
```

### 2. Confirm with Windows that the file holds the default comment

> [!WHY]
>
> This checks the file holds the comment sshepherd reported.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-dc.pub"
```

```text expected-result
256 SHA256:mFDwrmfiqkTj0NZumTo4i4IkN8GJbst3lSftuiR+zX0 tony@DESKTOP-NEW (ED25519)
```

### 3. Compare the comment with your user and computer name

> [!WHY]
>
> This checks the default comment names this user and computer.

```powershell shell-windows
"$env:USERNAME@$env:COMPUTERNAME"
```

```text expected-result
tony@DESKTOP-NEW
```

> [!TEARDOWN]
>
> [T13. Free Name DC](../common/teardown/T13-free-name-dc.md)

> [!NEXT]
>
> [06. Generate An RSA Key At A Full Path](06-generate-an-rsa-key-at-a-full-path.md)
