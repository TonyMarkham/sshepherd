# S58. Stopped Disabled Agent And App Agent Setup

> [!PURPOSE]
>
> Checks the console is not elevated, stops and disables the Windows agent, then has you turn on 1Password's or Bitwarden's SSH agent, which serves the Windows agent's pipe.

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
> The rest of this setup and the test type `sshepherd`, which a new console does not know.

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

### 3. Stop the agent

> [!WHY]
>
> The app can serve the Windows agent's pipe only while the Windows agent is stopped.

> [!CAUTION]
>
> This step and the next stop and disable the Windows agent, so `ssh` and `git` cannot use its keys until the teardown puts it back.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: run this step again, and approve the prompt.

> [!NOTE]
>
> Run this in your test console: `--elevate` shows a UAC prompt, so approve it.

```powershell shell-windows
sshepherd stop --elevate
```

```text expected-result __unverified__
stopped the SSH agent; its keys are kept, and come back when it starts
```

### 4. Disable the agent

> [!WHY]
>
> The app can serve the pipe only while the Windows agent is disabled too.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: run this step again, and approve the prompt.

> [!NOTE]
>
> Run this in your test console: `--elevate` shows a UAC prompt, so approve it.

```powershell shell-windows
sshepherd disable --elevate
```

> [!NOTE]
>
> The agent is already stopped, so nothing follows `disabled the SSH agent`.

```text expected-result __unverified__
disabled the SSH agent
```

### 5. Check the Windows agent is stopped and disabled

> [!WHY]
>
> The app can serve the pipe only once both have taken effect.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!WARNING]
>
> If it is not, run again whichever of steps 3 and 4 did not take effect, then check again.
>
> Do not go on until it shows `Stopped` and `Disabled`.

```text expected-result __unverified__
 Status StartType
 ------ ---------
Stopped  Disabled
```

### 6. Turn on the app's SSH agent

> [!WHY]
>
> The test needs the app's agent serving the Windows agent's pipe.

> [!NOTE]
>
> Turn it on by the app's own instructions.

> [!EXPECTED]
>
> The app's SSH agent setting is on; step 7 checks it serves the pipe.

### 7. Check the pipe is served

> [!WHY]
>
> The Windows agent is stopped, so only the app can be serving the pipe.

```powershell shell-windows
Test-Path \\.\pipe\openssh-ssh-agent
```

> [!WARNING]
>
> If it prints `False`, the app's SSH agent is not on yet: turn it on, by the app's own instructions, and check again.
>
> Do not go on until it prints `True`.

```text expected-result __unverified__
True
```

### 8. Check the app is running

> [!WHY]
>
> `status` names the app by its running process.

```powershell shell-windows
Get-Process 1Password, Bitwarden -ErrorAction SilentlyContinue
```

```text expected-result __unverified__
 NPM(K)    PM(M)      WS(M)     CPU(s)      Id  SI ProcessName
 ------    -----      -----     ------      --  -- -----------
     95   187.62     243.10      31.25   11208   1 1Password
     34    25.71      61.44       1.03   12940   1 1Password
     41    58.30      96.82       4.67   15376   1 1Password
```
