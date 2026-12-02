# Recorded Agent Setup

> [!PURPOSE]
>
> Records the agent's state and startup type, so the teardown can put back whatever the test changes.

### 1. Record the agent's state and startup type

> [!WHY]
>
> The teardown puts back the state and startup type recorded here.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run the $(@(Get-Content $record)[1]) first" }
    $service = Get-Service ssh-agent
    "$($service.Status) $($service.StartType)", 'Recorded Agent Teardown' | Set-Content $record
    Get-Content $record -TotalCount 1
}
```

> [!WARNING]
>
> If it stopped because a record is there, do not go on: run the teardown its message names, then start this setup again.

```text expected-result __unverified__
Running Automatic
```
