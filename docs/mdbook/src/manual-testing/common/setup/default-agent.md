# Default Agent Setup

> [!PURPOSE]
>
> Makes `ssh` use the Windows `ssh-agent` service and no other agent, after recording `SSH_AUTH_SOCK` for the teardown.

### 1. Check that no other SSH agent is running

> [!WHY]
>
> Another running agent changes what `sshepherd status` prints, and the test expects only the Windows service.

```powershell shell-windows
Get-Process ssh-agent, pageant -ErrorAction SilentlyContinue | Select-Object Name, Id
```

> [!WARNING]
>
> If it lists `pageant`, or more than one `ssh-agent`, stop here: close that program, then start this setup again.

> [!EXPECTED]
>
> A table with a `Name` and an `Id` column, and one row: `ssh-agent`, with its process ID.
>
> The process ID varies between runs.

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

If `SSH_AUTH_SOCK` is not set:

```text expected-result __unverified__
```

If `SSH_AUTH_SOCK` is set:

> [!EXPECTED]
>
> Its path, which varies between machines.
>
> Keep it: the teardown compares against it.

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
