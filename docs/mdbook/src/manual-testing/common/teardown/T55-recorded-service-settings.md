# T55. Recorded Service Settings Teardown

> [!PURPOSE]
>
> Puts back the agent's permissions and startup type from the setup's record, starts the agent, checks the permissions against the record, and checks the agent is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Put the agent's permissions and startup type back, and start it

> [!WHY]
>
> The setup and the test change who may control the agent and how it starts, and the baseline has it as the setup recorded it, running.

> [!NOTE]
>
> Putting back permissions or a startup type the agent already has, or starting a running agent, changes nothing.

> [!WARNING]
>
> In an ordinary console `sc.exe` fails with `Access is denied`, and nothing is put back.
>
> If the record is missing, this stops with an error and puts nothing back: the setup recorded nothing, so it changed nothing either.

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
>     $record = "$env:TEMP\sshepherd-test-setup.txt"
>     if (-not (Test-Path $record)) { throw "$record is missing, so nothing was put back" }
>     $lines = @(Get-Content $record)
>     $dacl = ($lines | Where-Object { $_ -like 'dacl *' }) -replace '^dacl ', ''
>     $start = ($lines | Where-Object { $_ -like 'start *' }) -replace '^start ', ''
>     sc.exe sdset ssh-agent $dacl
>     sc.exe config ssh-agent start= $start
>     Start-Service ssh-agent
> }
> ```
>
> > [!NOTE]
> >
> > If the agent takes a moment to start, PowerShell also prints a `WARNING: Waiting for service …` line.
>
> ```text expected-result __unverified__
> [SC] SetServiceObjectSecurity SUCCESS
> [SC] ChangeServiceConfig SUCCESS
> ```

### 2. Close the administrator console

> [!WHY]
>
> The tests run in your ordinary test console, not one with administrator rights.

> [!EXPECTED]
>
> The administrator console closes, and your test console is the one left open.

### 3. Check the permissions against the record

> [!WHY]
>
> This checks the agent's permissions are exactly as the setup found them, then deletes the record.

> [!NOTE]
>
> Run this in your test console.
>
> If there is no record, this says so, and checks nothing.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-setup.txt"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so the permissions can't be checked"; return }
    $dacl = (Get-Content $record | Where-Object { $_ -like 'dacl *' }) -replace '^dacl ', ''
    $now = (sc.exe sdshow ssh-agent) -join ''
    if ($now -match 'D:.*?(?=S:|$)' -and $Matches[0] -eq $dacl) { 'permissions are as they were' } else { Write-Warning "the agent's permissions are not as the setup found them; note this in your report" }
    Remove-Item $record
}
```

> [!WARNING]
>
> If it prints a warning that the permissions are not as the setup found them, the test fails.

```text expected-result __unverified__
permissions are as they were
```

### 4. Confirm the agent is running and starts at boot

> [!WHY]
>
> This checks that the agent is back at the baseline: running, and starting at boot.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!WARNING]
>
> If this or any step above differs from its expected result, the machine is not back at the baseline: do not start the next test.
>
> Run this teardown again, then [01. Windows SSH Agent](../../00-before-you-start/01-windows-ssh-agent.md) for whatever still differs.

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```
