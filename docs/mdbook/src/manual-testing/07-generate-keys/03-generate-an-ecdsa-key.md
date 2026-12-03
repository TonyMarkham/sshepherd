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

```text expected-result
Generating public/private ecdsa key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tony\.ssh\sshepherd-test-e
Your public key has been saved in C:\Users\tony\.ssh\sshepherd-test-e.pub
The key fingerprint is:
SHA256:ulY87iUjxWTYolDb4BdyJLByqEsgRSmHpuqZjczlx5s sshepherd test e
The key's randomart image is:
+---[ECDSA 256]---+
| o+o=.+          |
|o+o+ B +         |
|Bo+ o = +        |
|=o . o =         |
|o.  .  .S        |
|o. .   o+        |
|= B . ooo..      |
| B o ooo.+       |
|    .Eo..        |
+----[SHA256]-----+
created SHA256:ulY87iUjxWTYolDb4BdyJLByqEsgRSmHpuqZjczlx5s sshepherd test e (ecdsa-sha2-nistp256)
  private key, keep it secret: C:\Users\tony\.ssh\sshepherd-test-e
  public key, give it to servers and sites such as GitHub: C:\Users\tony\.ssh\sshepherd-test-e.pub
  next: run `sshepherd keys add C:\Users\tony\.ssh\sshepherd-test-e`
```

### 2. Confirm with Windows that the file holds an ECDSA key

> [!WHY]
>
> This checks the file holds an ECDSA key, as sshepherd reported.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-e.pub"
```

```text expected-result
256 SHA256:ulY87iUjxWTYolDb4BdyJLByqEsgRSmHpuqZjczlx5s sshepherd test e (ECDSA)
```

> [!TEARDOWN]
>
> [T11. Free Name E](../common/teardown/T11-free-name-e.md)

> [!NEXT]
>
> [04. Generate A Key With An Empty Comment](04-generate-a-key-with-an-empty-comment.md)
