# T06. Empty Agent And Key N Teardown

> [!PURPOSE]
>
> Adds back the keys the setup recorded, takes the test key out of the agent and deletes its files, then checks the files are gone and the agent holds what it did before.
>
> It ends by checking that the machine is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Add back the keys the setup recorded

> [!WHY]
>
> This undoes the last change the setup made, emptying the agent.

> [!NOTE]
>
> Run this in your test console.
>
> For each `.pub` file in your `.ssh` folder whose fingerprint is in the record, this adds the private key file beside it with Windows' `ssh-add`.
>
> The setup recorded only keys whose private key file is in `.ssh` with its `.pub` beside it.
>
> The record is deleted only when every key is back.
>
> For a key that has a passphrase, `ssh-add` asks `Enter passphrase for <file>:`, naming that key's private key file: type that key's passphrase and press Enter, and what you type does not show.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent-keys.txt"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so no keys were added back"; return }
    $keygen = "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe"
    $sshAdd = "$env:SystemRoot\System32\OpenSSH\ssh-add.exe"
    $fingerprintOf = { param($lines) foreach ($line in $lines) { if ($line -match ' (SHA256:\S+) ') { $Matches[1] } } }
    $wanted = @(& $fingerprintOf (Get-Content $record))
    foreach ($pub in Get-ChildItem "$HOME\.ssh\*.pub") {
        $fingerprint = @(& $fingerprintOf (& $keygen -lf $pub.FullName))
        $held = @(& $fingerprintOf (& $sshAdd -l))
        $private = $pub.FullName -replace '\.pub$', ''
        if ($fingerprint.Count -eq 1 -and $wanted -contains $fingerprint[0] -and $held -notcontains $fingerprint[0] -and (Test-Path $private)) {
            & $sshAdd $private
        }
    }
    $held = @(& $fingerprintOf (& $sshAdd -l))
    $missing = @($wanted | Where-Object { $held -notcontains $_ })
    if ($missing.Count -gt 0) {
        Write-Warning "these recorded keys are not back in the agent, so the record was kept: $($missing -join ', ')"
    } else {
        Remove-Item $record
        'every recorded key is back in the agent'
    }
}
```

> [!WARNING]
>
> If it ends with a `WARNING:` line naming keys, such as after a mistyped passphrase, run this step again, so it adds those keys and deletes the record.
>
> If a named key's private key file or its `.pub` file is no longer in your `.ssh` folder, note its fingerprint in your report: this teardown can't add it back, so once the line names only such keys, do step 2.

> [!EXPECTED]
>
> One `Identity added:` line for each of your keys added back, naming its file and comment, with a key that has a passphrase showing its `Enter passphrase for …:` prompt before its line.
>
> Then `every recorded key is back in the agent`.
>
> If the setup recorded `The agent has no identities.`, only `every recorded key is back in the agent` shows.

### 2. Only if step 1 still names a key whose files are gone: delete the record

> [!WHY]
>
> This teardown can't add that key back, and while the record is there every later setup that checks for it stops.

> [!CAUTION]
>
> This deletes the record of the keys the agent held: first note in your report every fingerprint step 1's `WARNING:` line names.

```powershell shell-windows
Remove-Item "$env:TEMP\sshepherd-test-agent-keys.txt"
```

```text expected-result __unverified__
```

### 3. Remove the test key

> [!WHY]
>
> This takes the test key out of the agent, in case a failure added it, and deletes its files.

> [!NOTE]
>
> Run this in your test console.
>
> Files named `sshepherd-test-…` are only ever made by these tests.
>
> The Windows agent keeps its keys while it is stopped, so a key's files are deleted only once the agent is running and no longer holds that key; otherwise this stops with a message and deletes nothing more.

```powershell shell-windows
& {
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    foreach ($key in "$HOME\.ssh\sshepherd-test-n") {
        if (Test-Path "$key.pub") {
            if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the files of $key were kept" }
            & "$openssh\ssh-add.exe" -d "$key.pub"
            $fingerprint = (& "$openssh\ssh-keygen.exe" -lf "$key.pub").Split(' ')[1]
            if ((& "$openssh\ssh-add.exe" -l) -match [regex]::Escape($fingerprint)) { throw "the agent still holds $fingerprint, so the files of $key were kept" }
        }
        Remove-Item $key, "$key.pub" -ErrorAction SilentlyContinue
    }
}
```

> [!WARNING]
>
> If it stopped with `the agent is not running …`, go on: the last step checks the agent, and says what to do.

> [!EXPECTED]
>
> One line from `ssh-add`, saying it removed the test key or could not remove it, or nothing if the test key's files are already gone.

### 4. Confirm the test files are gone

> [!WHY]
>
> This checks that step 3 deleted every file the setup made.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-n", "$HOME\.ssh\sshepherd-test-n.pub"
```

```text expected-result __unverified__
False
False
```

### 5. Confirm the agent holds what it did before

> [!WHY]
>
> This checks the agent against the list step 2 of the setup recorded.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines step 2 of the setup recorded.
>
> The keys added back may be in another order than the setup recorded them.

### 6. Confirm the agent is running and starts at boot

> [!WHY]
>
> This checks that the agent is back at the baseline: running, and starting at boot.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!WARNING]
>
> If this or any step above differs from its expected result, the machine is not back at the baseline: do not start the next test.
>
> Run this teardown again, then [01. Windows SSH Agent](../../00-before-you-start/01-windows-ssh-agent.md) for whatever still differs.

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```
