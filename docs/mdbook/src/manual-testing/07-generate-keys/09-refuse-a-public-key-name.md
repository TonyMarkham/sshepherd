# 09. Refuse A Public Key Name

> [!PURPOSE]
>
> `sshepherd keys generate` refuses a name ending in `.pub`, saying to give the private key's name instead, and makes nothing.

> [!SETUP]
>
> [S20. Free Names Y](../common/setup/S20-free-names-y.md)

### 1. Try to generate a key with a .pub name

> [!WHY]
>
> This checks that a `.pub` name is refused, with no `ssh-keygen` prompt or message before the error.

> [!CAUTION]
>
> If `ssh-keygen` runs anyway, it prints `Generating public/private ed25519 key pair.` and asks for a passphrase, and this step failed.
>
> Press Ctrl+C at the prompt, so no key is written, then note the failure and go on to the next step; the teardown deletes any key a failure made.

```powershell shell-windows
sshepherd keys generate sshepherd-test-y.pub
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.
>
> The name shows as you typed it.

```text expected-result __unverified__
sshepherd-test-y.pub names a public key; give the private key's name, without .pub, and the .pub is made beside it
```

### 2. Check the error is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the error from step 1 should not show.

> [!CAUTION]
>
> If `ssh-keygen` runs anyway and asks for a passphrase, this step failed.
>
> Press Ctrl+C at the prompt, so no key is written, then note the failure and go on to the next step.

```powershell shell-windows
sshepherd keys generate sshepherd-test-y.pub 2>$null
```

```text expected-result __unverified__
```

### 3. Check nothing was made

> [!WHY]
>
> This checks the refusal came before any file was written.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-y", "$HOME\.ssh\sshepherd-test-y.pub", "$HOME\.ssh\sshepherd-test-y.pub.pub"
```

```text expected-result __unverified__
False
False
False
```

> [!TEARDOWN]
>
> [T17. Free Names Y](../common/teardown/T17-free-names-y.md)

> [!NEXT]
>
> [10. Generate Refuses Without A Terminal](10-generate-refuses-without-a-terminal.md)
