# Empty Agent And Key N Setup

> [!PURPOSE]
>
> Checks the console and the agent, records the keys the agent holds in a file, makes a test key, then takes every key out of the agent, so a test starts from a running agent that holds no keys while key files exist.

### 1. Check your .ssh folder exists

> [!WHY]
>
> The test lists the key files in your `.ssh` folder, and this setup makes its test key there.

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

### 3. Check the agent is running

> [!WHY]
>
> `keys list` asks a running agent for its keys, and the teardown takes the test keys out of it.

```powershell shell-windows
& {
    $service = Get-Service ssh-agent
    if ($service.Status -ne 'Running' -or "$($service.StartType)" -ne 'Automatic') { throw "the agent is $($service.Status) $($service.StartType); this test needs it Running Automatic" }
    "$($service.Status) $($service.StartType)"
}
```

> [!WARNING]
>
> If it stopped, do not go on: if `sshepherd-test-agent.txt` is in your temporary folder, an earlier test's teardown is not finished, and the second line of that file names it: run that teardown; otherwise put the agent back with steps 3 to 6 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md), then run this step again.

```text expected-result __unverified__
Running Automatic
```

### 4. Record the keys the agent holds

> [!WHY]
>
> The teardown reads this record to add your keys back.

> [!IMPORTANT]
>
> You need the passphrase of each key the agent holds now, because the teardown adds it back with `ssh-add`, which asks for it.

> [!NOTE]
>
> This stops with an error, and records nothing, if a record from an earlier test is still there, if a file of the test key `sshepherd-test-n` is already there, if `ssh-add -l` printed nothing, or if any key the agent holds has no private key file in your `.ssh` folder with its `.pub` file beside it.
>
> The teardown can add back only keys whose private key file is in your `.ssh` folder with its `.pub` file beside it.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent-keys.txt"
    $key = "$HOME\.ssh\sshepherd-test-n"
    if (Test-Path $record) { throw "$record is left from an earlier test; run that test's teardown first" }
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    $list = @(& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l)
    if ($list.Count -eq 0) { throw "ssh-add -l printed nothing, so nothing was recorded" }
    $files = @(Get-ChildItem "$HOME\.ssh\*.pub" | Where-Object { Test-Path ($_.FullName -replace '\.pub$', '') } | ForEach-Object { ((& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf $_.FullName 2>$null) -split ' ')[1] })
    $missing = @($list | Where-Object { ($_ -split ' ')[1] -like 'SHA256:*' -and $files -notcontains ($_ -split ' ')[1] })
    if ($missing.Count -gt 0) { throw "no private key file with its .pub beside it in .ssh was found for $($missing -join '; '), so nothing was recorded" }
    $list | Set-Content $record
    Get-Content $record
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-n` is there, only this test makes that key: run the [Empty Agent And Key N Teardown](../teardown/empty-agent-and-key-n.md), then run this step again.
>
> If it stopped because a record is there and `sshepherd-test-agent-key-files.txt` is not, run the [Empty Agent And Key N Teardown](../teardown/empty-agent-and-key-n.md), then run this step again.
>
> If both records are there, run the teardown of whichever of these you ran last, then run this step again: [Recorded Agent Keys And Added Key RR Teardown](../teardown/recorded-agent-keys-and-added-key-rr.md), [Recorded Agent Keys And Added Key RC Teardown](../teardown/recorded-agent-keys-and-added-key-rc.md), [Recorded Agent Key Files And Added Key RA Teardown](../teardown/recorded-agent-key-files-and-added-key-ra.md) or [Emptied Agent With Recorded Key Files Teardown](../teardown/emptied-agent-with-recorded-key-files.md).
>
> If it stopped because `ssh-add -l` printed nothing, or because no private key file was found for one of the agent's keys, stop this test here: nothing has been changed, so there is nothing to tear down.

> [!EXPECTED]
>
> One line for each key the agent holds, each with its fingerprint, or `The agent has no identities.`
>
> Keep this output: the teardown checks the agent against it.

### 5. Make the test key

> [!WHY]
>
> The test needs at least one key file to list while the agent holds no keys.

> [!NOTE]
>
> This makes `sshepherd-test-n` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-n"
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test n'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!EXPECTED]
>
> One line: `256`, the new key's fingerprint starting `SHA256:`, `sshepherd test n` and `(ED25519)`.
>
> The fingerprint is different for every new key: note it, because the test looks for it.

### 6. Empty the agent

> [!WHY]
>
> The test starts from a running agent that holds no keys.

> [!CAUTION]
>
> The next command takes every key out of the agent, your own included, so `ssh` and `git` can't use your keys until the teardown adds them back.
>
> The Windows agent stores its keys across restarts, so they do not come back by themselves.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -D
```

```text expected-result __unverified__
All identities removed.
```
