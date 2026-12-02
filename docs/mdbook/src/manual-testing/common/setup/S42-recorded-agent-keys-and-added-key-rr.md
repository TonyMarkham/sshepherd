# S42. Recorded Agent Keys And Added Key RR Setup

> [!PURPOSE]
>
> Records the keys the agent holds and the private key file each comes from, and makes the test key `sshepherd-test-rr` and adds it to the agent.

### 1. Let this console run the build as sshepherd

> [!WHY]
>
> The test types `sshepherd`, which a new console does not know.

> [!NOTE]
>
> Run this at the root of the sshepherd repository, the folder you built in [00. Before You Start](../../00-before-you-start/00-before-you-start.md).

```powershell shell-windows
Set-Alias sshepherd (Resolve-Path .\target\release\sshepherd.exe)
```

> [!WARNING]
>
> If it prints an error, this console is not at the root of the repository: change to it, then run this step again.

```text expected-result __unverified__
```

### 2. Check what the agent holds and what the teardown can add back

> [!WHY]
>
> This shows which of the agent's keys the teardown can add back.

> [!NOTE]
>
> Run this in your test console, and run the rest of the test there.
>
> This stops with an error if a record of the agent's keys from an earlier test is still there, or a test key file named `sshepherd-test-rr`.
>
> It changes nothing.

```powershell shell-windows
& {
    $held = "$env:TEMP\sshepherd-test-agent-keys.txt"
    $files = "$env:TEMP\sshepherd-test-agent-key-files.txt"
    $key = "$HOME\.ssh\sshepherd-test-rr"
    if ((Test-Path $held) -or (Test-Path $files)) { throw "a record of the agent's keys is left from an earlier test; run that test's teardown first" }
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    $list = @(& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l)
    $pubs = @(Get-ChildItem "$HOME\.ssh" -Filter *.pub | Where-Object Name -notlike 'sshepherd-test-*' | ForEach-Object {
        [pscustomobject]@{ Fingerprint = ((& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf $_.FullName 2>$null) -split ' ')[1]; Private = $_.FullName -replace '\.pub$', '' }
    })
    $list | Where-Object { $_ -eq 'The agent has no identities.' }
    $list | Where-Object { ($_ -split ' ')[1] -like 'SHA256:*' } | ForEach-Object {
        $line = $_
        $fingerprint = ($line -split ' ')[1]
        $private = $pubs | Where-Object { $_.Fingerprint -eq $fingerprint -and (Test-Path $_.Private) } | Select-Object -First 1 -ExpandProperty Private
        if ($private) { "$fingerprint $private" } else { "$line (no file)" }
    }
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-rr` is there, only this test makes that key: run the [T37. Recorded Agent Keys And Added Key RR Teardown](../teardown/T37-recorded-agent-keys-and-added-key-rr.md), then start this setup again.
>
> If it stopped because a record is there and `sshepherd-test-agent-key-files.txt` is not, run the [T06. Empty Agent And Key N Teardown](../teardown/T06-empty-agent-and-key-n.md), then start this setup again.
>
> If both records are there, run the teardown of whichever of these you ran last, then start this setup again: [T37. Recorded Agent Keys And Added Key RR Teardown](../teardown/T37-recorded-agent-keys-and-added-key-rr.md), [T38. Recorded Agent Keys And Added Key RC Teardown](../teardown/T38-recorded-agent-keys-and-added-key-rc.md), [T40. Recorded Agent Key Files And Added Key RA Teardown](../teardown/T40-recorded-agent-key-files-and-added-key-ra.md) or [T41. Emptied Agent With Recorded Key Files Teardown](../teardown/T41-emptied-agent-with-recorded-key-files.md).
>
> If any line it printed ends `(no file)`, that line is the key as `ssh-add -l` lists it, comment included.
>
> If its comment starts `sshepherd test`, the key is left in the agent by an earlier test: the test key is `sshepherd-test-` and the letters after `sshepherd test`, and the row of [Teardown](../teardown/README.md) whose What it does names that key is the teardown to run; then start this setup again.
>
> Otherwise stop this test here, since nothing has been changed: the teardown could not add that key back.

> [!EXPECTED]
>
> One line for each key the agent holds: its `SHA256:` fingerprint, then the private key file in your `.ssh` folder whose `.pub` file has that fingerprint.
>
> When there is no such private key file, the line is instead the one `ssh-add -l` lists for that key, with its size, fingerprint, comment and type, followed by `(no file)`.
>
> When the agent holds no keys, the only line is `The agent has no identities.`

### 3. Record the agent's keys

> [!WHY]
>
> The test checks the agent against this list, and the teardown reads these two records to add back, from its own file, any of your keys a wrong removal took.

> [!IMPORTANT]
>
> You need the passphrase of each of your own keys that the agent holds, because if the test takes them out, the teardown adds them back with `ssh-add`, which asks for it.

> [!NOTE]
>
> This writes two files in your temporary folder: `sshepherd-test-agent-keys.txt` holds the lines `ssh-add -l` prints, and `sshepherd-test-agent-key-files.txt` holds one line for each key, its fingerprint then its private key file.
>
> When the agent holds no keys, the records are still written.
>
> This stops with an error, recording and changing nothing, if a record of the agent's keys is already there, if `ssh-add -l` printed nothing, or if any of the agent's keys has no private key file.

```powershell shell-windows
& {
    $held = "$env:TEMP\sshepherd-test-agent-keys.txt"
    $files = "$env:TEMP\sshepherd-test-agent-key-files.txt"
    if ((Test-Path $held) -or (Test-Path $files)) { throw "a record of the agent's keys is already there, so nothing was recorded; run the teardown of the test that left it first" }
    $list = @(& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l)
    if ($list.Count -eq 0) { throw "ssh-add -l printed nothing, so nothing was recorded" }
    $pubs = @(Get-ChildItem "$HOME\.ssh" -Filter *.pub | Where-Object Name -notlike 'sshepherd-test-*' | ForEach-Object {
        [pscustomobject]@{ Fingerprint = ((& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf $_.FullName 2>$null) -split ' ')[1]; Private = $_.FullName -replace '\.pub$', '' }
    })
    $keys = @($list | Where-Object { ($_ -split ' ')[1] -like 'SHA256:*' } | ForEach-Object {
        $line = $_
        $fingerprint = ($line -split ' ')[1]
        $private = $pubs | Where-Object { $_.Fingerprint -eq $fingerprint -and (Test-Path $_.Private) } | Select-Object -First 1 -ExpandProperty Private
        [pscustomobject]@{ Line = $line; Fingerprint = $fingerprint; Private = $private }
    })
    $missing = @($keys | Where-Object { -not $_.Private })
    if ($missing.Count -gt 0) { throw "no private key file was found for $($missing.Line -join '; '), so nothing was recorded" }
    [System.IO.File]::WriteAllLines($held, [string[]]$list)
    [System.IO.File]::WriteAllLines($files, [string[]]@($keys | ForEach-Object { "$($_.Fingerprint) $($_.Private)" }))
    $list | Where-Object { $_ -eq 'The agent has no identities.' }
    $keys | ForEach-Object { "$($_.Fingerprint) $($_.Private)" }
}
```

> [!WARNING]
>
> If it stopped because a record is already there, run the teardown step 2 names for it, which is this setup's own if you ran this step before, then start this setup again.
>
> If it stopped because `ssh-add -l` printed nothing, or because no private key file was found for one of the agent's keys, stop this test here: nothing has been changed, so there is nothing to tear down.

> [!EXPECTED]
>
> One line for each key recorded: its `SHA256:` fingerprint, then its private key file, the same lines step 2 printed.
>
> When the agent holds no keys, the only line is `The agent has no identities.`

### 4. Make the test key and add it to the agent

> [!WHY]
>
> The agent then holds at least one key that a wrong removal would take.

> [!NOTE]
>
> This makes `sshepherd-test-rr` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`, then adds it to the agent with Windows' own `ssh-add`.
>
> It stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rr"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test rr'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
}
```

> [!WARNING]
>
> If it stopped, the records from step 3 are already written: run the [T37. Recorded Agent Keys And Added Key RR Teardown](../teardown/T37-recorded-agent-keys-and-added-key-rr.md), which deletes them and `sshepherd-test-rr`, then start this setup again.

> [!EXPECTED]
>
> One line.
>
> `Identity added:`, the path of `sshepherd-test-rr` in your `.ssh` folder, and `(sshepherd test rr)`.
