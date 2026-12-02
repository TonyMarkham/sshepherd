# S57. Unset SSH_AUTH_SOCK And Free Test Pipe Setup

> [!PURPOSE]
>
> Checks the console is not elevated, and that no program serves the test pipe.

### 1. Check this console is not elevated

> [!WHY]
>
> The tests run from an ordinary console, one opened without **Run as administrator**.

```powershell shell-windows
([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
```

> [!WARNING]
>
> If it prints `True`, close this console, open an ordinary one, and start this setup again.
>
> Do not go on until it prints `False`.

```text expected-result __unverified__
False
```

### 2. Let this console run the build as sshepherd

> [!WHY]
>
> The test types `sshepherd`, which a new console does not know.

> [!NOTE]
>
> Run this at the root of the sshepherd repository, the folder you built in [00. Before You Start](../../00-before-you-start/00-before-you-start.md).

```powershell shell-windows
Set-Alias sshepherd (Resolve-Path .\target\release\sshepherd.exe)
```

> [!WARNING]
>
> If it prints an error, this console is not at the root of the repository: change to it, then run this step again.

```text expected-result __unverified__
```

### 3. Check that no program serves the test pipe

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
