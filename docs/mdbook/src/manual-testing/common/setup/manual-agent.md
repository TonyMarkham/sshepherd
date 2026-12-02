# Manual Agent Setup

> [!PURPOSE]
>
> Records the agent's state and startup type, then turns autostart off, so a test starts from an agent that starts only when asked.

### 1. Record the agent's state and startup type

> [!WHY]
>
> The teardown puts back the state and startup type recorded here.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run the $(@(Get-Content $record)[1]) first" }
    $service = Get-Service ssh-agent
    "$($service.Status) $($service.StartType)", 'Manual Agent Teardown' | Set-Content $record
    Get-Content $record -TotalCount 1
}
```

> [!WARNING]
>
> If it stopped because a record is there, do not go on: run the teardown its message names, then start this setup again.

```text expected-result __unverified__
Running Automatic
```

### 2. Turn autostart off

> [!WHY]
>
> The test starts from an agent that starts only when asked.

> [!CAUTION]
>
> The next command stops the agent from starting by itself at the next boot.
>
> The teardown puts its startup type back.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: do not go on, and go straight to the teardown.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt, so approve it.
>
> ```powershell shell-windows
> sshepherd autostart off --elevate
> ```
>
> ```text expected-result __unverified__
> turned autostart off: the SSH agent now starts only when asked
> ```
