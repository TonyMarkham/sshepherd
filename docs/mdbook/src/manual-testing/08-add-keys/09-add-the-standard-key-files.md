# 09. Add The Standard Key Files

> [!PURPOSE]
>
> `sshepherd keys add`, with no key named, adds the standard key files in your `.ssh` folder that exist, `id_ed25519`, `id_ecdsa` and `id_rsa`, in that order, and skips any the agent already holds without asking for its passphrase.

> [!SETUP]
>
> [S30. Recorded Agent Keys And Standard Key Files](../common/setup/S30-recorded-agent-keys-and-standard-key-files.md)

### 1. Add with no key named

> [!WHY]
>
> This checks which files `keys add` picks when none is named, and in what order.

> [!NOTE]
>
> Run this in your test console, which you type into.
>
> For each standard key that has a passphrase and is not in the agent yet, `ssh-add` asks for its passphrase: type it and press Enter; what you type is not shown.
>
> A key with no passphrase, or one the agent already holds, asks for nothing.

```powershell shell-windows
sshepherd keys add
```

```text expected-result __unverified__
Identity added: C:\Users\tony\.ssh\id_ed25519 (tony@DESKTOP-NEW)
added SHA256:J6Ga0hVNq3XiqDkzRupkbMHslE8xNwCnaZDlcZHp2Fs tony@DESKTOP-NEW (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it
```

### 2. Add with no key named again

> [!WHY]
>
> Every standard key is in the agent now, so each one should be skipped without a passphrase prompt.

```powershell shell-windows
sshepherd keys add
```

```text expected-result __unverified__
the SSH agent already holds SHA256:J6Ga0hVNq3XiqDkzRupkbMHslE8xNwCnaZDlcZHp2Fs tony@DESKTOP-NEW (ssh-ed25519)
```

### 3. Confirm with Windows that the agent holds every standard key

> [!WHY]
>
> This checks the agent itself holds each key step 1 added.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result __unverified__
256 SHA256:J6Ga0hVNq3XiqDkzRupkbMHslE8xNwCnaZDlcZHp2Fs tony@DESKTOP-NEW (ED25519)
```

> [!TEARDOWN]
>
> [T25. Recorded Agent Keys And Standard Key Files](../common/teardown/T25-recorded-agent-keys-and-standard-key-files.md)

> [!NEXT]
>
> [10. Refuse When There Are No Standard Key Files](10-refuse-when-there-are-no-standard-key-files.md)
