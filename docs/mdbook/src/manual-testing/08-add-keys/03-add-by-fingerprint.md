# 03. Add By Fingerprint

> [!PURPOSE]
>
> `sshepherd keys add`, given a key's fingerprint as `keys list` shows it, finds the key file in your `.ssh` folder that has that fingerprint and adds its private key to the agent.

> [!SETUP]
>
> [S24. Recorded Agent Keys And Key F](../common/setup/S24-recorded-agent-keys-and-key-f.md)

### 1. Read the key's fingerprint

> [!WHY]
>
> The next step passes this fingerprint to sshepherd.

> [!NOTE]
>
> This puts the fingerprint Windows' `ssh-keygen` gives for the test key in `$fingerprint`.

```powershell shell-windows
$fingerprint = (& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-f.pub").Split(' ')[1]
$fingerprint
```

> [!EXPECTED]
>
> One line: the fingerprint step 3 of the setup printed, starting `SHA256:`.

### 2. Add the key by its fingerprint

> [!WHY]
>
> This checks that `keys add` finds the key file with that fingerprint and adds it.

```powershell shell-windows
sshepherd keys add $fingerprint
```

> [!NOTE]
>
> `ssh-add`'s line names `sshepherd-test-f`, the private key file sshepherd found for the fingerprint.
>
> The key has no passphrase, so no passphrase is asked for.

> [!EXPECTED]
>
> Two lines.
>
> `Identity added:`, the path of `sshepherd-test-f` in your `.ssh` folder, and `(sshepherd test f)`.
>
> ``added``, the fingerprint step 3 of the setup printed, then ``sshepherd test f (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it``.

### 3. Confirm with Windows that the agent holds the key

> [!WHY]
>
> This checks the agent itself now holds the key.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> Every key line step 2 of the setup recorded, plus one more line, the same line the setup printed for the test key: `256`, its fingerprint, then `sshepherd test f (ED25519)`.
>
> If the setup recorded `The agent has no identities.`, that new line is the only output.

> [!TEARDOWN]
>
> [T21. Recorded Agent Keys And Key F](../common/teardown/T21-recorded-agent-keys-and-key-f.md)

> [!NEXT]
>
> [04. Add By Public Key File](04-add-by-public-key-file.md)
