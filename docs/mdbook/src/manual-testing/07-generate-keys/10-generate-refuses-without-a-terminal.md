# 10. Generate Refuses Without A Terminal

> [!PURPOSE]
>
> `sshepherd keys generate`, when its standard input is not a terminal, refuses at once instead of letting `ssh-keygen` wait for a passphrase nobody can type, and makes nothing.

> [!SETUP]
>
> [S21. Free Name T](../common/setup/S21-free-name-t.md)

### 1. Generate with no terminal

> [!WHY]
>
> Piping in an empty string stands in for nobody at the keyboard, so the error should appear at once, with no `ssh-keygen` prompt or message, and the console should not wait for input.

> [!CAUTION]
>
> If `ssh-keygen` runs anyway, prints `Generating public/private ed25519 key pair.` or a passphrase prompt, or the console waits, this step failed.
>
> Press Ctrl+C, so no key is written, then note the failure and go on to the next step; the teardown deletes any key a failure made.

```powershell shell-windows
"" | sshepherd keys generate sshepherd-test-t
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.

```text expected-result
keys generate needs a terminal to ask for a passphrase [crates\cli\src\commands\keys_command.rs:326:5]
```

### 2. Check nothing was made

> [!WHY]
>
> This checks the refusal came before any file was written.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-t", "$HOME\.ssh\sshepherd-test-t.pub"
```

```text expected-result
False
False
```

> [!TEARDOWN]
>
> [T18. Free Name T](../common/teardown/T18-free-name-t.md)

> [!NEXT]
>
> [08. Add Keys](../08-add-keys/README.md)
