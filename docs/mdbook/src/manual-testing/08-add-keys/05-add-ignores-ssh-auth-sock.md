# 05. Add Ignores SSH_AUTH_SOCK

> [!PURPOSE]
>
> `sshepherd keys add` puts the key into the agent it checked, the Windows service at `\\.\pipe\openssh-ssh-agent`, even when `SSH_AUTH_SOCK` in the console points somewhere else.

> [!SETUP]
>
> [S26. Recorded Agent Keys And Key S](../common/setup/S26-recorded-agent-keys-and-key-s.md)

### 1. Point SSH_AUTH_SOCK at a pipe where no agent is

> [!WHY]
>
> The test needs `SSH_AUTH_SOCK` to point away from the Windows agent.

> [!NOTE]
>
> This lasts until step 4 removes it, or until you close the console.

```powershell shell-windows
$env:SSH_AUTH_SOCK = '\\.\pipe\sshepherd-test-nothing'
```

```text expected-result __unverified__
```

### 2. Check that Windows' ssh-add now finds no agent

> [!WHY]
>
> Windows' own `ssh-add` follows `SSH_AUTH_SOCK`, so with it set this way it cannot reach the Windows agent.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result __unverified__
Error connecting to agent: No such file or directory
```

### 3. Add the key with SSH_AUTH_SOCK still set

> [!WHY]
>
> This checks that `keys add` adds the key to the Windows agent rather than refusing.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-s"
```

> [!NOTE]
>
> The key has no passphrase, so no passphrase is asked for.

> [!EXPECTED]
>
> Two lines.
>
> `Identity added:`, the path of `sshepherd-test-s` in your `.ssh` folder, and `(sshepherd test s)`.
>
> ``added``, the fingerprint step 3 of the setup printed, then ``sshepherd test s (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it``.

### 4. Remove the variable

> [!WHY]
>
> With `SSH_AUTH_SOCK` gone, Windows' `ssh-add` talks to `\\.\pipe\openssh-ssh-agent` again.

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 5. Confirm with Windows that the Windows agent holds the key

> [!WHY]
>
> This checks the key went to the Windows agent.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> Every key line step 2 of the setup recorded, plus one more line, the same line the setup printed for the test key: `256`, its fingerprint, then `sshepherd test s (ED25519)`.
>
> If the setup recorded `The agent has no identities.`, that new line is the only output.

> [!TEARDOWN]
>
> [T23. Recorded Agent Keys And Key S](../common/teardown/T23-recorded-agent-keys-and-key-s.md)

> [!NEXT]
>
> [06. Add With A Wrong Passphrase](06-add-with-a-wrong-passphrase.md)
