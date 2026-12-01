# Default Agent Setup

> [!PURPOSE]
>
> Makes `ssh` use the Windows `ssh-agent` service and no other agent, after recording `SSH_AUTH_SOCK` for the teardown.

### 1. Check that no other SSH agent is running

> [!WHY]
>
> Another running agent changes what `sshepherd status` prints, and the test expects only the Windows service.

```powershell shell-windows
Get-Process ssh-agent, pageant, 1password, bitwarden -ErrorAction SilentlyContinue | Select-Object Name, Id
```

> [!NOTE]
>
> The process ID varies between runs.

> [!WARNING]
>
> If it lists `pageant`, `1Password`, `Bitwarden`, or more than one `ssh-agent`, stop here: close that program, or turn off its SSH agent, then start this setup again.

```text expected-result __unverified__
Name         Id
----         --
ssh-agent  4120
```

### 2. Check that ssh has no IdentityAgent setting

> [!WHY]
>
> An `IdentityAgent` setting points `ssh` at another agent, and the test expects `ssh` to use the Windows service.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent '
```

> [!WARNING]
>
> If it prints an `identityagent` line, stop here: the test needs no `IdentityAgent` line in `~/.ssh/config`.

```text expected-result __unverified__
```

### 3. Record SSH_AUTH_SOCK

> [!WHY]
>
> The teardown compares `SSH_AUTH_SOCK` with this value after step 4 removes it.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

> [!NOTE]
>
> If `SSH_AUTH_SOCK` is set, this prints its path instead, which varies between machines.

```text expected-result __unverified__
```

### 4. Take SSH_AUTH_SOCK out of this console

> [!WHY]
>
> With `SSH_AUTH_SOCK` unset, `ssh` uses the Windows service's pipe, as the test expects.

> [!NOTE]
>
> Run the rest of the test in this console: a new console gets `SSH_AUTH_SOCK` back if it is set for your account.

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK -ErrorAction SilentlyContinue
```

```text expected-result __unverified__
```
