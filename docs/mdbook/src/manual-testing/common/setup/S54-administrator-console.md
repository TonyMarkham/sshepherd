# S54. Administrator Console Setup

> [!PURPOSE]
>
> Checks you are in a console opened with **Run as administrator**, and lets that console run the build as `sshepherd`.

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
> In that console, change to the root of the sshepherd repository: step 2 sets the `sshepherd` alias there.

```powershell shell-windows
([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
```

> [!WARNING]
>
> If it prints `False`, this console is not elevated: open a PowerShell 7 console with **Run as administrator**, and start this setup again there.
>
> Do not go on until it prints `True`.

```text expected-result __unverified__
True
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
