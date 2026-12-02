# Disabled Stopped Default Agent Teardown

> [!PURPOSE]
>
> Puts back the agent's state and startup type that the setup recorded, deletes the record and checks the agent, then gets `SSH_AUTH_SOCK` back and checks it matches what the setup recorded.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Put back the agent's state and startup type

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

### 2. Confirm the agent is back as it was

> [!WHY]
>
> This checks the agent against the line step 5 of the setup printed.

> [!NOTE]
>
> Run this in the same **Run as administrator** console as step 1.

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

### 3. Close the administrator console

> [!WHY]
>
> The tests run in your ordinary test console, not one with administrator rights.

> [!EXPECTED]
>
> The administrator console closes, and your test console is the one left open.

### 4. Close the test console

> [!WHY]
>
> Step 4 of the setup removed `SSH_AUTH_SOCK` from this console only, and only a new console gets it back.

> [!EXPECTED]
>
> The console window closes.

### 5. Check SSH_AUTH_SOCK in a new console

> [!WHY]
>
> This checks that `SSH_AUTH_SOCK` is back to what step 3 of the setup recorded.

> [!NOTE]
>
> Open a new PowerShell 7 console, not one opened with **Run as administrator**, and run this there.
>
> This is now your test console, so give it the `sshepherd` alias again, as step 2 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md) does.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

If step 3 of the setup printed nothing:

```text expected-result __unverified__
```

If step 3 of the setup printed a path:

> [!EXPECTED]
>
> The same path.
