# Disabled Agent Setup

> [!PURPOSE]
>
> Records the agent's state and startup type, then disables the agent, leaving it running, so a test starts from a running, disabled agent.

### 1. Record the agent's state and startup type

> [!WHY]
>
> The teardown puts back the state and startup type recorded here.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run the $(@(Get-Content $record)[1]) first" }
    $service = Get-Service ssh-agent
    "$($service.Status) $($service.StartType)", 'Disabled Agent Teardown' | Set-Content $record
    Get-Content $record -TotalCount 1
}
```

> [!WARNING]
>
> If it stopped because a record is there, do not go on: run the teardown its message names, then start this setup again.

```text expected-result __unverified__
Running Automatic
```

### 2. Disable the agent

> [!WHY]
>
> The test starts from a running, disabled agent.

> [!CAUTION]
>
> The next command disables the agent.
>
> It keeps running, so `ssh` and `git` can still use your keys, but if it stops before the teardown, it can't start again, and they can't use your keys until the teardown starts it.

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
> sshepherd disable --elevate
> ```
>
> ```text expected-result __unverified__
> disabled the SSH agent; it keeps running until `sshepherd stop` stops it
> ```
