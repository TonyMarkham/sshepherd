# 03. Remove By Key File

> [!PURPOSE]
>
> `sshepherd keys remove`, given one of a key's files, either the private key or its `.pub`, takes that key out of the agent and leaves both files where they are.

> [!SETUP]
>
> [S40. Recorded Agent Keys And Added Key RK](../common/setup/S40-recorded-agent-keys-and-added-key-rk.md)

### 1. Remove the key by its private key file

> [!WHY]
>
> This checks `keys remove` reads the key from its private key file's `.pub`.

```powershell shell-windows
sshepherd keys remove "$HOME\.ssh\sshepherd-test-rk"
```

> [!EXPECTED]
>
> One line: `removed`, the fingerprint step 3 of the setup printed, then ``sshepherd test rk (ssh-ed25519); it won't come back when the agent restarts``.

### 2. Confirm with Windows that the agent no longer holds the key

> [!WHY]
>
> This checks the key really left the agent.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines step 2 of the setup recorded, with no line for the test key's fingerprint or `sshepherd test rk`.

### 3. Add the key back with Windows' ssh-add

> [!WHY]
>
> This puts the key in the agent again, so the next step can remove it by its `.pub` file.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" "$HOME\.ssh\sshepherd-test-rk"
```

> [!EXPECTED]
>
> One line: `Identity added:`, the path of `sshepherd-test-rk` in your `.ssh` folder, and `(sshepherd test rk)`.

### 4. Remove the key by its public key file

> [!WHY]
>
> This checks `keys remove` reads the key from its `.pub` file.

```powershell shell-windows
sshepherd keys remove "$HOME\.ssh\sshepherd-test-rk.pub"
```

> [!EXPECTED]
>
> One line: `removed`, the fingerprint step 3 of the setup printed, then ``sshepherd test rk (ssh-ed25519); it won't come back when the agent restarts``.

### 5. Confirm with Windows that the agent no longer holds the key

> [!WHY]
>
> This checks the key left the agent again.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines step 2 of the setup recorded, with no line for the test key's fingerprint or `sshepherd test rk`.

### 6. Confirm both key files are untouched

> [!WHY]
>
> `keys remove` must leave the key files alone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-rk", "$HOME\.ssh\sshepherd-test-rk.pub"
```

```text expected-result __unverified__
True
True
```

> [!TEARDOWN]
>
> [T35. Recorded Agent Keys And Added Key RK](../common/teardown/T35-recorded-agent-keys-and-added-key-rk.md)

> [!NEXT]
>
> [04. Remove A Damaged Key File](04-remove-a-damaged-key-file.md)
