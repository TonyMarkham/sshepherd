# Recorded Agent And Added Key R Setup

> [!PURPOSE]
>
> Checks the console and the agent, records the keys the agent holds and its state and startup type, and makes the test key `sshepherd-test-r` and adds it to the agent.

### 1. Check your .ssh folder exists

> [!WHY]
>
> The tests add keys from your `.ssh` folder, and the setup makes its test key there.

```powershell shell-windows
Test-Path "$HOME\.ssh"
```

```text expected-result __unverified__
True
```

### 2. Check the agent is running and enabled

> [!WHY]
>
> The tests need a running, enabled agent to add keys to.

```powershell shell-windows
sshepherd status
```

> [!WARNING]
>
> If the first line does not start with `running (automatic)`, do not go on: if `sshepherd-test-agent.txt` is in your temporary folder, an earlier test's teardown is not finished, and the second line of that file names it: run that teardown; otherwise put the agent back with steps 3 to 6 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md), then run this step again.

> [!EXPECTED]
>
> Its first line starts with `running (automatic)`.

### 3. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> Windows' `ssh-add`, which this setup and its teardown run, talks to the Windows agent only while `SSH_AUTH_SOCK` is not set.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 4. Record the keys the agent holds

> [!WHY]
>
> The test, and the teardown, check the agent against this list.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or `The agent has no identities.`
>
> Keep the output: it is checked against later.

### 5. Record the agent's state and startup type

> [!WHY]
>
> The teardown starts the agent again, if the test left it stopped, and deletes this record.

> [!NOTE]
>
> This stops with an error, and records nothing, if a record from an earlier test is still there, or if the agent is not running with startup type Automatic, as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) needs.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run the $(@(Get-Content $record)[1]) first" }
    $key = "$HOME\.ssh\sshepherd-test-r"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    $service = Get-Service ssh-agent
    if ("$($service.Status) $($service.StartType)" -ne 'Running Automatic') { throw "the agent is $($service.Status) $($service.StartType), not Running Automatic as Before You Start needs; put it back with steps 3 to 6 of Before You Start" }
    "$($service.Status) $($service.StartType)", 'Recorded Agent And Added Key R Teardown' | Set-Content $record
    Get-Content $record -TotalCount 1
}
```

> [!WARNING]
>
> If it stopped because a record is there, do not go on: run the teardown its message names, then run this step again.
>
> If it stopped because the agent is not Running Automatic, put it back with steps 3 to 6 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md), then run this step again.
>
> If it stopped because `sshepherd-test-r` is there, run whichever of these teardowns belongs to the test that left it, then run this step again: [Free Name R Teardown](../teardown/free-name-r.md) or [Recorded Agent And Added Key R Teardown](../teardown/recorded-agent-and-added-key-r.md).

```text expected-result __unverified__
Running Automatic
```

### 6. Make the test key and add it to the agent

> [!WHY]
>
> The test checks this key is still in the agent after a restart.

> [!NOTE]
>
> This makes `sshepherd-test-r` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`, then adds it to the agent with Windows' own `ssh-add`.
>
> It stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-r"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test r'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-r` is there, run whichever of these teardowns belongs to the test that left it, then start this setup again: [Free Name R Teardown](../teardown/free-name-r.md) or [Recorded Agent And Added Key R Teardown](../teardown/recorded-agent-and-added-key-r.md).

> [!EXPECTED]
>
> One line.
>
> `Identity added:`, the path of `sshepherd-test-r` in your `.ssh` folder, and `(sshepherd test r)`.
