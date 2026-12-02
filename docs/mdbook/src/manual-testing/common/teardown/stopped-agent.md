# Stopped Agent Teardown

> [!PURPOSE]
>
> Starts the agent the setup or the test stopped, deletes the setup's record, and checks the agent is back as it was.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Start the agent and delete the record

> [!WHY]
>
> This puts the agent back to running, as the setup recorded it, and removes the record so the next setup can write its own.

> [!NOTE]
>
> Run this in your test console.
>
> The test never changes the startup type, so this needs no administrator rights.

> [!WARNING]
>
> If it stops because the startup type is not Automatic, the record belongs to another test that changed it: leave the record, run the teardown of the last test whose teardown you did not finish, then run this step again.

```powershell shell-windows
& {
    $ErrorActionPreference = 'Stop'
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so there is nothing to put back"; return }
    if ("$((Get-Service ssh-agent).StartType)" -ne 'Automatic') { throw "the startup type is not Automatic, so $record is another test's: leave it, and run the teardown of the last test whose teardown you did not finish" }
    if ((Get-Service ssh-agent).Status -ne 'Running') { Start-Service ssh-agent }
    Remove-Item $record
}
```

> [!NOTE]
>
> If there is no record, a `WARNING:` line says so.
>
> If the agent takes a moment to start, PowerShell prints a `WARNING: Waiting for service …` line.

```text expected-result __unverified__
```

### 2. Confirm the agent is back as it was

> [!WHY]
>
> This checks that the agent is running and starts at boot, as the setup recorded.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result
 Status StartType
 ------ ---------
Running Automatic
```
