# Stopped Agent And Free Name S Setup

> [!PURPOSE]
>
> Checks the console, checks the test key's names are free, records the agent's state and startup type, then stops the agent, so a test can make a key while the agent is stopped.

### 1. Check your .ssh folder exists

> [!WHY]
>
> `keys generate` makes its key files in your `.ssh` folder, and making a missing `.ssh` folder is not tested here.

```powershell shell-windows
Test-Path "$HOME\.ssh"
```

```text expected-result __unverified__
True
```

### 2. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> Windows' `ssh-add`, which this setup and its teardown run, talks to the Windows agent only while `SSH_AUTH_SOCK` is not set.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 3. Check the test key's names are free

> [!WHY]
>
> The test makes `sshepherd-test-s`, and must never write over a key of that name.

> [!NOTE]
>
> This changes nothing, and stops with an error if a file of the test key `sshepherd-test-s` is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-s"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    "$key is free"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-s` is there, run whichever of these teardowns belongs to the test that left it, then run this step again: [Recorded Agent Keys And Key S Teardown](../teardown/recorded-agent-keys-and-key-s.md) or [Stopped Agent And Free Name S Teardown](../teardown/stopped-agent-and-free-name-s.md).

> [!EXPECTED]
>
> One line: the path of `sshepherd-test-s` in your `.ssh` folder, then `is free`.

### 4. Record the agent's state and startup type

> [!WHY]
>
> The teardown starts the agent again and deletes this record, so the agent ends as it was.

> [!NOTE]
>
> This stops with an error, and records nothing, if a record from an earlier test is still there, or if the agent is not running with startup type Automatic, as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) needs.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run the $(@(Get-Content $record)[1]) first" }
    $service = Get-Service ssh-agent
    if ("$($service.Status) $($service.StartType)" -ne 'Running Automatic') { throw "the agent is $($service.Status) $($service.StartType), not Running Automatic as Before You Start needs; put it back with steps 3 to 6 of Before You Start" }
    "$($service.Status) $($service.StartType)", 'Stopped Agent And Free Name S Teardown' | Set-Content $record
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

### 5. Stop the agent

> [!WHY]
>
> The test makes a key while the agent is stopped.

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` can't use your keys until the teardown starts the agent again.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: do not run the rest of the setup, and go straight to the teardown.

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
