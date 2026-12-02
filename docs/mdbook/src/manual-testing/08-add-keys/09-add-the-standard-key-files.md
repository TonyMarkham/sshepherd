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

> [!EXPECTED]
>
> One result for each standard private key file step 2 of the setup listed, in the order `id_ed25519`, `id_ecdsa`, `id_rsa`.
>
> For a key the agent did not hold: `Enter passphrase for` and its path, only if it has a passphrase; then `Identity added:`, its path and its comment in brackets; then `added`, its fingerprint, its comment and its type in brackets, then ``; the agent keeps it until `sshepherd keys remove` removes it``.
>
> For a key the agent already holds: one line, `the SSH agent already holds`, its fingerprint, its comment and its type in brackets.
>
> Note the fingerprint on each `added` line: step 3 and the teardown look for them.

### 2. Add with no key named again

> [!WHY]
>
> Every standard key is in the agent now, so each one should be skipped without a passphrase prompt.

```powershell shell-windows
sshepherd keys add
```

> [!EXPECTED]
>
> One line for each standard private key file step 2 of the setup listed, in the order `id_ed25519`, `id_ecdsa`, `id_rsa`: `the SSH agent already holds`, its fingerprint, its comment and its type in brackets.
>
> No passphrase is asked for, and there is no `Identity added:` line.

### 3. Confirm with Windows that the agent holds every standard key

> [!WHY]
>
> This checks the agent itself holds each key step 1 added.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> Every key line step 3 of the setup recorded, plus one line for each `added` line in step 1, with the same fingerprint.
>
> If the setup recorded `The agent has no identities.`, the new lines are the only output.
>
> Every fingerprint step 2 showed is in this list.

> [!TEARDOWN]
>
> [T25. Recorded Agent Keys And Standard Key Files](../common/teardown/T25-recorded-agent-keys-and-standard-key-files.md)

> [!NEXT]
>
> [10. Refuse When There Are No Standard Key Files](10-refuse-when-there-are-no-standard-key-files.md)
