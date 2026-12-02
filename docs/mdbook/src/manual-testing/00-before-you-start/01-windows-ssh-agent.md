# 01. Windows SSH Agent

> [!PURPOSE]
>
> Every test needs a Windows machine with the OpenSSH Client optional feature, which provides the `ssh-agent` service and `C:\Windows\System32\OpenSSH\ssh-add.exe` and `ssh-keygen.exe`.
>
> If the agent is not already running and starting at boot, steps 3 and 4 below make it start at boot and start it.
>
> That change stays after the tests: no doc puts the agent back.
>
> These steps set the baseline every teardown puts the machine back to.

> [!IMPORTANT]
>
> Run these steps in order before the first test.
>
> Run them in an ordinary PowerShell 7 console, not one opened with **Run as administrator**.

### 1. Check that the OpenSSH Client feature is installed

> [!WHY]
>
> Every test uses the Windows `ssh-agent` service, and the setups and teardowns run its `ssh-add.exe` and `ssh-keygen.exe`.

```powershell shell-windows
Test-Path "$env:SystemRoot\System32\OpenSSH\ssh-add.exe", "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe"
```

> [!WARNING]
>
> If either line is `False`, the OpenSSH Client optional feature is not installed: add it in Windows' optional features, then run this step again.

```text expected-result
True
True
```

### 2. Check that the agent is running and starts at boot

> [!WHY]
>
> Every test assumes the agent is running and starts at boot.

> [!NOTE]
>
> Windows installs the agent Disabled, so on a machine that has never used it, this shows something else.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!WARNING]
>
> If it shows anything other than `Running Automatic`, do step 3.
>
> Otherwise, skip steps 3, 4 and 5.
>
> Keep what it shows: steps 3 and 4 change it, and no doc puts it back.

```text expected-result
 Status StartType
 ------ ---------
Running Automatic
```

### 3. Only if step 2 showed something else: make the agent start at boot

> [!WHY]
>
> Every test needs the agent starting at boot.

> [!CAUTION]
>
> This change, and starting the agent in step 4, stay after the tests.
>
> No doc puts the agent back to what step 2 showed.

> [!WARNING]
>
> If you decline the UAC prompt, nothing changes, and the tests can't start until you have run this in a console opened with **Run as administrator**.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Open a PowerShell 7 console with **Run as administrator**, approve the UAC prompt, and run this there.
> >
> > It does not use `sshepherd`, so that console needs no alias.
>
> ```powershell shell-windows
> Set-Service ssh-agent -StartupType Automatic
> ```
>
> ```text expected-result
> ```

### 4. Only if step 2 showed something else: start the agent

> [!WHY]
>
> Every test needs the agent running.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in the console you opened with **Run as administrator** in step 3.
> >
> > Close it once this is done, and go back to your test console.
>
> ```powershell shell-windows
> Start-Service ssh-agent
> ```
>
> > [!NOTE]
> >
> > If the agent takes a moment to start, PowerShell prints a `WARNING: Waiting for service …` line.
>
> ```text expected-result
> ```

### 5. Only if you did steps 3 and 4: check the agent again

> [!WHY]
>
> This checks that steps 3 and 4 put the agent in that state.

> [!NOTE]
>
> Run this in your test console.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!WARNING]
>
> If it still shows anything else, do not start the tests.

```text expected-result
 Status StartType
 ------ ---------
Running Automatic
```

### 6. Make your .ssh folder if it is not there

> [!WHY]
>
> The tests make and look for key files in your `.ssh` folder, and making a missing one is not tested here.

> [!NOTE]
>
> This leaves the folder alone if it is already there, then shows whether it is.

```powershell shell-windows
New-Item -ItemType Directory -Force "$HOME\.ssh" | Out-Null
Test-Path "$HOME\.ssh"
```

```text expected-result
True
```

### 7. Check that no other SSH agent is running

> [!WHY]
>
> Another running agent changes what `sshepherd status` prints, and the tests expect only the Windows service.

```powershell shell-windows
Get-Process ssh-agent, pageant -ErrorAction SilentlyContinue | Select-Object Name, Id
```

> [!WARNING]
>
> If it lists `pageant`, or more than one `ssh-agent`, stop here: close that program, then run this step again.

```text expected-result
Name         Id
----         --
ssh-agent 10028
```

### 8. Check that ssh has no IdentityAgent setting

> [!WHY]
>
> An `IdentityAgent` setting points `ssh` at another agent, and the tests expect `ssh` to use the Windows service.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent '
```

> [!WARNING]
>
> If it prints an `identityagent` line, stop here: the tests need no `IdentityAgent` line in `~/.ssh/config`.

```text expected-result
```

### 9. Check that SSH_AUTH_SOCK is not set for your account or the machine

> [!WHY]
>
> `SSH_AUTH_SOCK` points `ssh` and `ssh-add` at another agent, and a value set for your account or the machine is in every new console the tests open.

```powershell shell-windows
[Environment]::GetEnvironmentVariable('SSH_AUTH_SOCK', 'User')
[Environment]::GetEnvironmentVariable('SSH_AUTH_SOCK', 'Machine')
```

> [!WARNING]
>
> If it prints a path, `SSH_AUTH_SOCK` is set for your account or the machine, and the tests need it unset there: stop here, and do not start the tests.

```text expected-result
```

> [!NEXT]
>
> [02. Git For Windows Agent](02-git-for-windows-agent.md)
