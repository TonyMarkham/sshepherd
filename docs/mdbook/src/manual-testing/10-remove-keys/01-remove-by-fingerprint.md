# 01. Remove By Fingerprint

> [!PURPOSE]
>
> `sshepherd keys remove`, given a key's fingerprint as `keys list` shows it, takes that key out of the agent and says so, with the note that on Windows it won't come back when the agent restarts.

> [!SETUP]
>
> [S38. Recorded Agent Keys And Added Key RF](../common/setup/S38-recorded-agent-keys-and-added-key-rf.md)

### 1. Remove the key by its fingerprint

> [!WHY]
>
> This checks `keys remove` finds the key the agent holds with that fingerprint.

> [!NOTE]
>
> The part in brackets gives the test key's fingerprint, as Windows' `ssh-keygen` reads it from the key's `.pub` file: the same one step 3 of the setup printed, `SHA256:` included.

```powershell shell-windows
sshepherd keys remove (& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-rf.pub").Split(' ')[1]
```

> [!EXPECTED]
>
> One line: `removed`, the fingerprint step 3 of the setup printed, then ``sshepherd test rf (ssh-ed25519); it won't come back when the agent restarts``.

### 2. Confirm with Windows that the agent no longer holds the key

> [!WHY]
>
> This checks the key really left the agent.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines step 2 of the setup recorded, with no line for the test key's fingerprint or `sshepherd test rf`.

### 3. Confirm the key files are untouched

> [!WHY]
>
> `keys remove` must leave the key files alone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-rf", "$HOME\.ssh\sshepherd-test-rf.pub"
```

```text expected-result __unverified__
True
True
```

> [!TEARDOWN]
>
> [T33. Recorded Agent Keys And Added Key RF](../common/teardown/T33-recorded-agent-keys-and-added-key-rf.md)

> [!NEXT]
>
> [02. Remove A Key Not Held](02-remove-a-key-not-held.md)
