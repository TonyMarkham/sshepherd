# 12. Add Refuses Without A Terminal

> [!PURPOSE]
>
> `sshepherd keys add`, for a key the agent does not hold, refuses at once when there is no terminal for `ssh-add` to ask for a passphrase at, rather than waiting forever.

> [!SETUP]
>
> [S33. Recorded Agent Keys And Key T](../common/setup/S33-recorded-agent-keys-and-key-t.md)

### 1. Add the key with no terminal

> [!WHY]
>
> sshepherd cannot tell whether a key has a passphrase without reading the private key, which it never does, so it needs a terminal even for this key with none.

> [!NOTE]
>
> Piping in empty input stands in for nobody at the keyboard.

```powershell shell-windows
"" | sshepherd keys add "$HOME\.ssh\sshepherd-test-t"
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.
>
> The error shows at once, on standard error, with no passphrase prompt and no `ssh-add` output.

```text expected-result __unverified__
keys add needs a terminal to ask for a passphrase
```

### 2. Confirm with Windows that the key was not added

> [!WHY]
>
> This checks the refusal left the agent alone.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines step 2 of the setup recorded, with no line for `sshepherd test t`.

> [!TEARDOWN]
>
> [T28. Recorded Agent Keys And Key T](../common/teardown/T28-recorded-agent-keys-and-key-t.md)

> [!NEXT]
>
> [13. Keys Survive A Restart](13-keys-survive-a-restart.md)
