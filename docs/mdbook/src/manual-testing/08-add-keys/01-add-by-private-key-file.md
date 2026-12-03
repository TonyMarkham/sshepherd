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

```text expected-result
Identity added: C:\Users\tony\.ssh\sshepherd-test-a (sshepherd test a)
added SHA256:rK4vdfY93XoHX7QJLmCEM93Kvm6BUKEQCYhBepA1n+8 sshepherd test a (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it
```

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

```text expected-result
in agent      SHA256:rK4vdfY93XoHX7QJLmCEM93Kvm6BUKEQCYhBepA1n+8 sshepherd test a (ssh-ed25519)  C:\Users\tony\.ssh\sshepherd-test-a
```

### 3. Confirm with Windows that the agent holds the key

> [!WHY]
>
> This checks the agent itself now holds the key.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result
256 SHA256:rK4vdfY93XoHX7QJLmCEM93Kvm6BUKEQCYhBepA1n+8 sshepherd test a (ED25519)
```

> [!TEARDOWN]
>
> [T19. Recorded Agent Keys And Key A](../common/teardown/T19-recorded-agent-keys-and-key-a.md)

> [!NEXT]
>
> [02. Add A Key Already Held](02-add-a-key-already-held.md)
