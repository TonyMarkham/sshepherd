# Stopped Disabled Agent And App Agent Setup

> [!PURPOSE]
>
> Checks the console, that no other SSH agent is running, and that `ssh` in this console uses the Windows agent, records the Windows agent's state and startup type, stops and disables it, then has you turn on 1Password's or Bitwarden's SSH agent, which serves the Windows agent's pipe.

### 1. Check you have 1Password or Bitwarden

> [!WHY]
>
> This test is optional, and needs 1Password or Bitwarden, with its SSH agent.

> [!WARNING]
>
> If you have neither, skip this test: it is the last test, so you have finished [Manual Testing](../../README.md).

> [!EXPECTED]
>
> You have 1Password or Bitwarden, with its SSH agent.

### 2. Check the app's SSH agent setting is off

> [!WHY]
>
> The teardown turns the setting off, so it must be off now for the teardown to leave it as it was.

> [!NOTE]
>
> Look in the app's settings, by its own instructions.

> [!WARNING]
>
> If it is on, skip this test: nothing has been changed yet, so there is nothing to tear down, and it is the last test, so you have finished [Manual Testing](../../README.md).

> [!EXPECTED]
>
> The app's SSH agent setting is off.

### 3. Check that 01. Report A Running Agent has passed

> [!WHY]
>
> That test shows what `status` prints with no other agent, which this test's results build on.

> [!WARNING]
>
> If it did not pass, skip this test and note in your report why: nothing has been changed yet, so there is nothing to tear down.

> [!EXPECTED]
>
> Your report records [01. Report A Running Agent](../../01-status/01-report-a-running-agent.md) as passed.

### 4. Check this console is not elevated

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

### 5. Check that no other SSH agent is running

> [!WHY]
>
> Another running agent changes what `sshepherd status` prints, and the test expects only the Windows service.

```powershell shell-windows
Get-Process ssh-agent, pageant -ErrorAction SilentlyContinue | Select-Object Name, Id
```

> [!WARNING]
>
> If it lists `pageant`, or more than one `ssh-agent`, stop here: close that program, then start this setup again.
>
> The test starts its own other agent later; none may be running yet.

> [!EXPECTED]
>
> A table with a `Name` and an `Id` column, and one row: `ssh-agent`, with its process ID.
>
> The process ID varies between runs.

### 6. Check that ssh has no IdentityAgent setting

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

### 7. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> `SSH_AUTH_SOCK` points `ssh` at another agent, and the test expects `ssh` in this console to look for the Windows pipe.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 8. Record the agent's state and startup type

> [!WHY]
>
> The teardown puts back the state and startup type recorded here.

> [!NOTE]
>
> This stops with an error, and records nothing, if a record from an earlier test is still there, or if the agent is not running with startup type Automatic, as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) needs.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run the $(@(Get-Content $record)[1]) first" }
    $service = Get-Service ssh-agent
    if ("$($service.Status) $($service.StartType)" -ne 'Running Automatic') { throw "the agent is $($service.Status) $($service.StartType), not Running Automatic as Before You Start needs; put it back with steps 3 to 6 of Before You Start" }
    "$($service.Status) $($service.StartType)", 'Stopped Disabled Agent And App Agent Teardown' | Set-Content $record
    Get-Content $record -TotalCount 1
}
```

> [!WARNING]
>
> If it stopped because a record is there, do not go on: run the teardown its message names, then run this step again.
>
> If it stopped because the agent is not Running Automatic, put it back with steps 3 to 6 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md), then run this step again.

```text expected-result __unverified__
Running Automatic
```

### 9. Stop the agent

> [!WHY]
>
> The app can serve the Windows agent's pipe only while the Windows agent is stopped.

> [!CAUTION]
>
> This step and the next stop and disable the Windows agent, so `ssh` and `git` cannot use its keys until the teardown puts it back as step 8 recorded.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: run this step again, and approve the prompt.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt, so approve it.
>
> ```powershell shell-windows
> sshepherd stop --elevate
> ```
>
> ```text expected-result __unverified__
> stopped the SSH agent; its keys are kept, and come back when it starts
> ```

### 10. Disable the agent

> [!WHY]
>
> The app can serve the pipe only while the Windows agent is disabled too.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: run this step again, and approve the prompt.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt, so approve it.
>
> ```powershell shell-windows
> sshepherd disable --elevate
> ```
>
> > [!NOTE]
> >
> > The agent is already stopped, so nothing follows `disabled the SSH agent`.
>
> ```text expected-result __unverified__
> disabled the SSH agent
> ```

### 11. Check the Windows agent is stopped and disabled

> [!WHY]
>
> The app can serve the pipe only once both have taken effect.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!WARNING]
>
> If it is not, run again whichever of steps 9 and 10 did not take effect, then check again.
>
> Do not go on until it shows `Stopped` and `Disabled`.

```text expected-result __unverified__
 Status StartType
 ------ ---------
Stopped  Disabled
```

### 12. Turn on the app's SSH agent

> [!WHY]
>
> The test needs the app's agent serving the Windows agent's pipe.

> [!NOTE]
>
> Turn it on by the app's own instructions.

> [!EXPECTED]
>
> The app's SSH agent setting is on; step 13 checks it serves the pipe.

### 13. Check the pipe is served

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

### 14. Check the app is running

> [!WHY]
>
> `status` names the app by its running process.

```powershell shell-windows
Get-Process 1Password, Bitwarden -ErrorAction SilentlyContinue
```

> [!EXPECTED]
>
> One or more rows named `1Password` or `Bitwarden`: these apps usually run several processes.
>
> Their numbers differ on every machine.
