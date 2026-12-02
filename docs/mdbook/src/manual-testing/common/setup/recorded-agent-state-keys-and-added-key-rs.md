# Recorded Agent State, Keys And Added Key RS Setup

> [!PURPOSE]
>
> Checks the console, records the agent's state and startup type and the keys it holds, and makes the test key `sshepherd-test-rs` and adds it to the agent.

### 1. Check that 01. Add By Private Key File has passed

> [!WHY]
>
> That test shows the test keys' `keys list` rows are right, which this test relies on.

> [!WARNING]
>
> If it did not pass, skip this test and note in your report why: nothing has been changed yet, so there is nothing to tear down.

> [!EXPECTED]
>
> Your report records [01. Add By Private Key File](../../08-add-keys/01-add-by-private-key-file.md) as passed.

### 2. Check your .ssh folder exists

> [!WHY]
>
> The test works with keys whose files are in your `.ssh` folder, and the setup makes its test key there.

```powershell shell-windows
Test-Path "$HOME\.ssh"
```

```text expected-result __unverified__
True
```

### 3. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> Windows' `ssh-add`, which this setup and its teardown run, talks to the Windows agent only while `SSH_AUTH_SOCK` is not set.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 4. Record the agent's state and startup type

> [!WHY]
>
> The teardown starts the agent again if it is not running, as recorded here.

> [!NOTE]
>
> This stops with an error, and records nothing, if a record from an earlier test is still there, or a test key file named `sshepherd-test-rs`, or if the agent is not running with startup type Automatic, as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) needs.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run the $(@(Get-Content $record)[1]) first" }
    $key = "$HOME\.ssh\sshepherd-test-rs"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    $service = Get-Service ssh-agent
    if ("$($service.Status) $($service.StartType)" -ne 'Running Automatic') { throw "the agent is $($service.Status) $($service.StartType), not Running Automatic as Before You Start needs; put it back with steps 3 to 6 of Before You Start" }
    "$($service.Status) $($service.StartType)", 'Recorded Agent State, Keys And Added Key RS Teardown' | Set-Content $record
    Get-Content $record -TotalCount 1
}
```

> [!WARNING]
>
> If it stopped because a record is there, do not go on: run the teardown its message names, then run this step again.
>
> If it stopped because the agent is not Running Automatic, put it back with steps 3 to 6 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md), then run this step again.
>
> If it stopped because `sshepherd-test-rs` is there, run the [Recorded Agent State, Keys And Added Key RS Teardown](../teardown/recorded-agent-state-keys-and-added-key-rs.md), then run this step again.

```text expected-result __unverified__
Running Automatic
```

### 5. Record the keys the agent holds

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

### 6. Make the test key and add it to the agent

> [!WHY]
>
> The test removes this key, then restarts the agent to check it stays out.

> [!NOTE]
>
> This makes `sshepherd-test-rs` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`, then adds it to the agent with Windows' own `ssh-add`.
>
> It stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rs"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test rs'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-rs` is there, run the [Recorded Agent State, Keys And Added Key RS Teardown](../teardown/recorded-agent-state-keys-and-added-key-rs.md), then start this setup again.

> [!EXPECTED]
>
> Two lines.
>
> `Identity added:`, the path of `sshepherd-test-rs` in your `.ssh` folder, and `(sshepherd test rs)`.
>
> `256`, the new key's fingerprint starting `SHA256:`, `sshepherd test rs` and `(ED25519)`.
>
> The fingerprint is different for every new key: note it, because the test looks for it.
