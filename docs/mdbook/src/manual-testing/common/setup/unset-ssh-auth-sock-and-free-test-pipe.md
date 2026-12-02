# Unset SSH_AUTH_SOCK And Free Test Pipe Setup

> [!PURPOSE]
>
> Checks the console, that no other SSH agent is running, and that `ssh` in this console uses the Windows agent, then checks no program serves the pipe `sshepherd-test-nothing`.

### 1. Check that 01. Report A Running Agent has passed

> [!WHY]
>
> That test shows what `status` prints with no other agent, which this test's results build on.

> [!WARNING]
>
> If it did not pass, skip this test and note in your report why: nothing has been changed yet, so there is nothing to tear down.

> [!EXPECTED]
>
> Your report records [01. Report A Running Agent](../../01-status/01-report-a-running-agent.md) as passed.

### 2. Check this console is not elevated

> [!WHY]
>
> The tests run from an ordinary console, one opened without **Run as administrator**.

```powershell shell-windows
([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
```

> [!WARNING]
>
> If it prints `True`, close this console, open an ordinary one, change to the root of the repository, set the `sshepherd` alias as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) says, and check again.
>
> Do not go on until it prints `False`.

```text expected-result __unverified__
False
```

### 3. Check that no other SSH agent is running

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

### 4. Check that ssh has no IdentityAgent setting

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

### 5. Record that SSH_AUTH_SOCK is not set

> [!WHY]
>
> The test changes `SSH_AUTH_SOCK` in this console only, and the teardown takes it out again.

```powershell shell-windows
"SSH_AUTH_SOCK=$env:SSH_AUTH_SOCK"
```

> [!WARNING]
>
> If anything follows the `=`, open a new console, change to the root of the repository, set the `sshepherd` alias as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) says, and check again.

```text expected-result __unverified__
SSH_AUTH_SOCK=
```

### 6. Check that no program serves the test pipe

> [!WHY]
>
> The test needs a pipe nobody serves.

```powershell shell-windows
Test-Path \\.\pipe\sshepherd-test-nothing
```

> [!WARNING]
>
> If it prints `True`, a program serves that pipe, and this test can't show a pipe nobody serves: quit that program, then check again.
>
> Do not go on until it prints `False`.

```text expected-result __unverified__
False
```
