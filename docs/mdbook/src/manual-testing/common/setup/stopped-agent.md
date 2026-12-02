# Stopped Agent Setup

> [!PURPOSE]
>
> Records the agent's state and startup type, then stops the agent, so a test starts from a stopped agent.

### 1. Record the agent's state and startup type

> [!WHY]
>
> The teardown starts the agent again and deletes this record, so the agent ends as it was.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run the $(@(Get-Content $record)[1]) first" }
    $service = Get-Service ssh-agent
    if ("$($service.Status) $($service.StartType)" -ne 'Running Automatic') { throw "the agent is $($service.Status) $($service.StartType), not Running Automatic as Before You Start needs; put it back with steps 3 to 6 of Before You Start" }
    "$($service.Status) $($service.StartType)", 'Stopped Agent Teardown' | Set-Content $record
    Get-Content $record -TotalCount 1
}
```

> [!WARNING]
>
> If it stopped because a record is there, do not go on: run the teardown its message names, then run this step again.
>
> If it stopped because the agent is not Running Automatic, put it back with steps 3 to 6 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md), then run this step again.

```text expected-result
Running Automatic
```

### 2. Stop the agent

> [!WHY]
>
> The test starts from a stopped agent.

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` can't use your keys until the teardown starts the agent again.

> [!WARNING]
>
> If you decline the UAC prompt, or press **No**, sshepherd prints `the administrator prompt was declined`, with a code location in square brackets, and the agent keeps running: do not go on with the test, and run its teardown.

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
> ```text expected-result
> stopped the SSH agent; its keys are kept, and come back when it starts
> ```
