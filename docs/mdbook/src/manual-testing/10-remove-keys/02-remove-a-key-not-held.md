# 02. Remove A Key Not Held

> [!PURPOSE]
>
> `sshepherd keys remove`, given the fingerprint of a key the agent does not hold, refuses with an error that says so and names `sshepherd keys list`.

> [!SETUP]
>
> [S39. Recorded Agent Keys And Key RN](../common/setup/S39-recorded-agent-keys-and-key-rn.md)

### 1. Remove the key the agent does not hold

> [!WHY]
>
> This checks the error for a key the agent does not hold.

> [!NOTE]
>
> The part in brackets gives the test key's fingerprint, as Windows' `ssh-keygen` reads it from the key's `.pub` file: the same one step 3 of the setup printed, `SHA256:` included.

```powershell shell-windows
sshepherd keys remove (& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-rn.pub").Split(' ')[1]
```

> [!NOTE]
>
> The line ends with one code location in square brackets, which this leaves out because its file, line and column change with the code.

```text expected-result
the SSH agent does not hold SHA256:Lc8dR2wQf5zN1tXk7bVm3pJh9sYg0uEa6oKi4nTq/yI; `sshepherd keys list` shows the keys it does [crates\cli\src\commands\keys_command.rs:303:24]
```

### 2. Check the error is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the error should not show.

```powershell shell-windows
sshepherd keys remove (& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-rn.pub").Split(' ')[1] 2>$null
```

```text expected-result
```

### 3. Confirm with Windows that nothing was removed

> [!WHY]
>
> This checks the refusal left the agent alone.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result
The agent has no identities.
```

> [!TEARDOWN]
>
> [T34. Recorded Agent Keys And Key RN](../common/teardown/T34-recorded-agent-keys-and-key-rn.md)

> [!NEXT]
>
> [03. Remove By Key File](03-remove-by-key-file.md)
