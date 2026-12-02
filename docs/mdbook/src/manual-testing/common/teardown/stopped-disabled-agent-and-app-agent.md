# Stopped Disabled Agent And App Agent Teardown

> [!PURPOSE]
>
> Has you turn off the app's SSH agent, checks the pipe is free, then puts back the Windows agent's state and startup type that the setup recorded and checks it.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Turn off the app's SSH agent

> [!WHY]
>
> The pipe must be free before the Windows agent starts again.

> [!NOTE]
>
> Turn it off by the app's own instructions.

> [!EXPECTED]
>
> The app's SSH agent setting is off; step 3 checks the pipe is free.

### 2. Check whether the Windows agent is stopped

> [!WHY]
>
> Step 3 applies only while the Windows agent is stopped.

> [!NOTE]
>
> Run this in the ordinary test console.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> This is the state the setup left.
>
> If the setup stopped before `stop` took effect, the table shows `Running Automatic`; if it stopped before `disable` took effect, `Stopped Automatic`.

```text expected-result __unverified__
 Status StartType
 ------ ---------
Stopped  Disabled
```

### 3. Only if Status shows Stopped: confirm the pipe is gone

> [!WHY]
>
> Any other Status means the Windows agent serves the pipe, so there is nothing to check.

```powershell shell-windows
Test-Path \\.\pipe\openssh-ssh-agent
```

> [!WARNING]
>
> If it prints `True`, the app still serves the pipe: turn its SSH agent off, and check again.
>
> Do not go on until it prints `False`.

```text expected-result __unverified__
False
```

### 4. Put back the agent's state and startup type

> [!WHY]
>
> This undoes what the setup and the test changed, and removes the record so the next setup can write its own.

> [!WARNING]
>
> In an ordinary console the service commands fail, such as `Set-Service` with `Access is denied`, and nothing is put back.
>
> If you decline the UAC prompt, nothing is put back, so do not run any other test until you have run this in a console opened with **Run as administrator**.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Open a PowerShell 7 console with **Run as administrator**, approve the UAC prompt, and run this there.
> >
> > It does not use `sshepherd`, so that console needs no alias.
>
> ```powershell shell-windows
> & {
>     $ErrorActionPreference = 'Stop'
>     $record = "$env:TEMP\sshepherd-test-agent.txt"
>     if (-not (Test-Path $record)) { Write-Warning "$record is missing, so there is nothing to put back"; return }
>     $status, $startType = (Get-Content $record -TotalCount 1) -split ' '
>     if ($status -eq 'Running') {
>         Set-Service ssh-agent -StartupType Manual
>         Start-Service ssh-agent
>     } else {
>         Stop-Service ssh-agent
>     }
>     Set-Service ssh-agent -StartupType $startType
>     Remove-Item $record
> }
> ```
>
> > [!NOTE]
> >
> > If there is no record, a `WARNING:` line says so.
> >
> > If the agent takes a moment to start or stop, PowerShell prints a `WARNING: Waiting for service …` line.
>
> ```text expected-result __unverified__
> ```

### 5. Confirm the agent is back as it was

> [!WHY]
>
> This checks the agent against the line step 8 of the setup printed.

> [!NOTE]
>
> Run this in the same **Run as administrator** console as step 4.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> If the setup printed a different line, the table shows that state instead.

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```

### 6. Close the administrator console

> [!WHY]
>
> The tests run in your ordinary test console, not one with administrator rights.

> [!EXPECTED]
>
> The administrator console closes, and your test console is the one left open.
