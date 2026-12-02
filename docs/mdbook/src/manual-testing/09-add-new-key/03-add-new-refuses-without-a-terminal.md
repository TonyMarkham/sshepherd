# 03. Add New Refuses Without A Terminal

> [!PURPOSE]
>
> `sshepherd keys add-new` refuses at once when there is no terminal for `ssh-keygen` and `ssh-add` to ask for a passphrase at, before anything is made.

> [!SETUP]
>
> [S37. Recorded Agent Keys And Free Name D](../common/setup/S37-recorded-agent-keys-and-free-name-d.md)

### 1. Make and add a key with no terminal

> [!WHY]
>
> Piping in empty input stands in for nobody at the keyboard, so the error should show at once.

```powershell shell-windows
"" | sshepherd keys add-new sshepherd-test-d
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.
>
> The error shows at once, on standard error, with no `ssh-keygen` output and no passphrase prompt.

```text expected-result __unverified__
keys add-new needs a terminal to ask for a passphrase
```

### 2. Check no key file was made

> [!WHY]
>
> This checks the refusal came before anything was made.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-d", "$HOME\.ssh\sshepherd-test-d.pub"
```

```text expected-result __unverified__
False
False
```

### 3. Confirm with Windows that the agent's keys are unchanged

> [!WHY]
>
> This checks the refusal left the agent alone.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines step 2 of the setup recorded.

> [!TEARDOWN]
>
> [T32. Recorded Agent Keys And Free Name D](../common/teardown/T32-recorded-agent-keys-and-free-name-d.md)

> [!NEXT]
>
> [10. Remove Keys](../10-remove-keys/README.md)
