# 02. Add A Key Already Held

> [!PURPOSE]
>
> `sshepherd keys add`, given a key the agent already holds, says so and skips it without running `ssh-add`, so nobody types a passphrase for nothing.

> [!SETUP]
>
> [S23. Recorded Agent Keys And Added Key H](../common/setup/S23-recorded-agent-keys-and-added-key-h.md)

### 1. Add the key the agent already holds

> [!WHY]
>
> This checks that `keys add` reports a held key instead of adding it again.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-h"
```

> [!NOTE]
>
> There is no `Identity added:` line and no passphrase prompt, because `ssh-add` does not run.

```text expected-result
the SSH agent already holds SHA256:8bqVmN8FV9xfBz5bviqVQA2sTkkdt4HtjDL/XtIdnSA sshepherd test h (ssh-ed25519)
```

### 2. Check the message is on standard output

> [!WHY]
>
> The message is a result, so it should still show with standard error hidden.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-h" 2>$null
```

```text expected-result
the SSH agent already holds SHA256:8bqVmN8FV9xfBz5bviqVQA2sTkkdt4HtjDL/XtIdnSA sshepherd test h (ssh-ed25519)
```

### 3. Add it again with no terminal

> [!WHY]
>
> A key the agent already holds needs no passphrase, so the command should not need a terminal.

> [!NOTE]
>
> Piping in empty input stands in for nobody at the keyboard.

```powershell shell-windows
"" | sshepherd keys add "$HOME\.ssh\sshepherd-test-h"
```

> [!NOTE]
>
> There is no `keys add needs a terminal to ask for a passphrase` error.

```text expected-result
the SSH agent already holds SHA256:8bqVmN8FV9xfBz5bviqVQA2sTkkdt4HtjDL/XtIdnSA sshepherd test h (ssh-ed25519)
```

### 4. Confirm with Windows that the agent holds the key once

> [!WHY]
>
> This checks the agent holds no second copy of the key.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result
256 SHA256:8bqVmN8FV9xfBz5bviqVQA2sTkkdt4HtjDL/XtIdnSA sshepherd test h (ED25519)
```

> [!TEARDOWN]
>
> [T20. Recorded Agent Keys And Added Key H](../common/teardown/T20-recorded-agent-keys-and-added-key-h.md)

> [!NEXT]
>
> [03. Add By Fingerprint](03-add-by-fingerprint.md)
