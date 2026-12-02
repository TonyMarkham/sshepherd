# Administrator Console And Sole Agent Setup

> [!PURPOSE]
>
> Checks you are in a console opened with **Run as administrator**, that no other SSH agent is running, `ssh` has no `IdentityAgent` setting and `SSH_AUTH_SOCK` is not set in that console.

### 1. Check this console is elevated

> [!WHY]
>
> The test checks `--elevate` in a console that already has administrator rights.

> [!NOTE]
>
> This whole test only works in a PowerShell 7 console opened with **Run as administrator**: in an ordinary console the rest of the test means nothing.
>
> Opening that console shows a UAC prompt: approve it.
>
> If you decline it, no administrator console opens and nothing has changed, so open one again and approve the prompt before you go on.
>
> In that console, change to the root of the sshepherd repository and set the `sshepherd` alias, as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) says.

```powershell shell-windows
([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
```

> [!WARNING]
>
> If it prints `False`, this console is not elevated: open a PowerShell 7 console with **Run as administrator**, change to the root of the repository, set the `sshepherd` alias as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) says, and check again there.
>
> Do not go on until it prints `True`.

```text expected-result __unverified__
True
```

### 2. Check that no other SSH agent is running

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

### 3. Check that ssh has no IdentityAgent setting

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

### 4. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> `SSH_AUTH_SOCK` points `ssh` at another agent, and the test expects `ssh` to use the Windows service.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```
