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

```text expected-result
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tony\.ssh\sshepherd-test-empty
Your public key has been saved in C:\Users\tony\.ssh\sshepherd-test-empty.pub
The key fingerprint is:
SHA256:dWtysiE6r0t8NFlSIVaiPRFL56pRHn7+FvAmSVvxVZo 
The key's randomart image is:
+--[ED25519 256]--+
|        Bo=.    o|
|       = O  .  o.|
|      . B + .oE. |
|       + Oo....  |
|      . S.=*+    |
|     . = =+B+    |
|      * . oo .   |
|     . +   ..    |
|      oo.  ..    |
+----[SHA256]-----+
created SHA256:dWtysiE6r0t8NFlSIVaiPRFL56pRHn7+FvAmSVvxVZo (ssh-ed25519)
  private key, keep it secret: C:\Users\tony\.ssh\sshepherd-test-empty
  public key, give it to servers and sites such as GitHub: C:\Users\tony\.ssh\sshepherd-test-empty.pub
  next: run `sshepherd keys add C:\Users\tony\.ssh\sshepherd-test-empty`
```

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

```text expected-result
256 SHA256:dWtysiE6r0t8NFlSIVaiPRFL56pRHn7+FvAmSVvxVZo no comment (ED25519)
```

> [!TEARDOWN]
>
> [T12. Free Name Empty](../common/teardown/T12-free-name-empty.md)

> [!NEXT]
>
> [05. Generate A Key With The Default Comment](05-generate-a-key-with-the-default-comment.md)
