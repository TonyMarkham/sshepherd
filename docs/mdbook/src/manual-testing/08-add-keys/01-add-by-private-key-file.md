# 01. Add By Private Key File

> [!PURPOSE]
>
> `sshepherd keys add`, given a private key file, adds that key to the agent with Windows' own `ssh-add`, and says it was added as `keys list` shows it, with the note that the agent keeps it until it is removed.

> [!SETUP]
>
> [S22. Recorded Agent Keys And Key A](../common/setup/S22-recorded-agent-keys-and-key-a.md)

### 1. Add the key by its private key file

> [!WHY]
>
> This checks what `keys add` does with a private key file, and what it says.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-a"
```

> [!NOTE]
>
> The key has no passphrase, so no passphrase is asked for.

> [!EXPECTED]
>
> Two lines.
>
> `Identity added:`, the path of `sshepherd-test-a` in your `.ssh` folder, and `(sshepherd test a)`.
>
> ``added``, the fingerprint step 3 of the setup printed, then ``sshepherd test a (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it``.

### 2. Check keys list shows the key in the agent

> [!WHY]
>
> This checks that sshepherd sees the key in the agent.

```powershell shell-windows
sshepherd keys list | Select-String 'sshepherd-test-a$'
```

> [!NOTE]
>
> `Select-String` filters only standard output, so if one of your own `.pub` files cannot be read, a `skipped …` line for it shows too.

> [!EXPECTED]
>
> One row: `in agent`, six spaces, so the fingerprint lines up with the `not in agent` rows, the fingerprint from step 3 of the setup, `sshepherd test a (ssh-ed25519)`, two spaces, and the path of `sshepherd-test-a` in your `.ssh` folder.

### 3. Confirm with Windows that the agent holds the key

> [!WHY]
>
> This checks the agent itself now holds the key.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> Every key line step 2 of the setup recorded, plus one more line, the same line the setup printed for the test key: `256`, its fingerprint, then `sshepherd test a (ED25519)`.
>
> If the setup recorded `The agent has no identities.`, that new line is the only output.

> [!TEARDOWN]
>
> [T19. Recorded Agent Keys And Key A](../common/teardown/T19-recorded-agent-keys-and-key-a.md)

> [!NEXT]
>
> [02. Add A Key Already Held](02-add-a-key-already-held.md)
