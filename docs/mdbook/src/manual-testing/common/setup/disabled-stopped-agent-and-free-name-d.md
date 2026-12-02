# Disabled Stopped Agent And Free Name D Setup

> [!PURPOSE]
>
> Checks the console and that no `sshepherd-test-d` key is there, records the agent's state and startup type, then disables and stops the agent, so a test starts from a stopped, disabled agent.

### 1. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> The teardown runs Windows' own `ssh-add`, which talks to the Windows agent only while `SSH_AUTH_SOCK` is not set.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 2. Check no sshepherd-test-d key is there

> [!WHY]
>
> Step 8 of the test checks that `keys add-new` made nothing.

> [!NOTE]
>
> This changes nothing, and stops with an error if a file of the key is there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-d"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    'no sshepherd-test-d files'
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-d` is there, run whichever of these teardowns belongs to the test that left it, then start this setup again: [Disabled Stopped Agent And Free Name D Teardown](../teardown/disabled-stopped-agent-and-free-name-d.md), [Recorded Agent Keys And Free Name D Teardown](../teardown/recorded-agent-keys-and-free-name-d.md) or [Stopped Agent And Free Name D Teardown](../teardown/stopped-agent-and-free-name-d.md).

```text expected-result __unverified__
no sshepherd-test-d files
```

### 3. Record the agent's state and startup type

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
    "$($service.Status) $($service.StartType)", 'Disabled Stopped Agent And Free Name D Teardown' | Set-Content $record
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

### 4. Disable the agent

> [!WHY]
>
> The test starts from a stopped, disabled agent.

> [!CAUTION]
>
> This step and the next disable and stop the agent, so `ssh` and `git` can't use your keys until the teardown puts the agent back.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined` and changes nothing: run this step again, and approve the prompt.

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

### 5. Stop the agent

> [!WHY]
>
> A disabled agent keeps running until it is stopped, and the test needs it stopped.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined` and stops nothing: run this step again, and approve the prompt.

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
