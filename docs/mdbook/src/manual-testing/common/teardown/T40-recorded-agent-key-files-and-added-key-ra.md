# T40. Recorded Agent Key Files And Added Key RA Teardown

> [!PURPOSE]
>
> Takes the test key `sshepherd-test-ra` out of the agent and deletes its files, adds back the keys the setup recorded, checks them, then deletes the records.
>
> It ends by checking that the machine is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Remove the test key

> [!WHY]
>
> This takes the test key out of the agent, in case the test failed before removing it, and deletes its files.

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
    foreach ($key in "$HOME\.ssh\sshepherd-test-ra") {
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
> If it stopped with `the agent still holds …`, note that as a failure in your report, then run this step again.
>
> If it stopped with `the agent is not running …`, go on: the last step checks the agent, and says what to do.

> [!EXPECTED]
>
> One line from `ssh-add`, saying it removed the test key or could not remove it, or nothing if the test key's files are already gone.

### 2. Add back your keys

> [!WHY]
>
> This adds back each of your keys from the private key file the setup recorded for it.

> [!NOTE]
>
> Type each key's passphrase when `ssh-add` asks for it.
>
> If there is no record of the files, no keys are added and this says so.

```powershell shell-windows
& {
    $files = "$env:TEMP\sshepherd-test-agent-key-files.txt"
    if (-not (Test-Path $files)) { Write-Warning "$files is missing, so no keys are added back"; return }
    Get-Content $files | ForEach-Object { & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" ($_ -split ' ', 2)[1] }
}
```

> [!EXPECTED]
>
> For each file the setup recorded, a passphrase prompt naming the file if the key has a passphrase, then a line starting `Identity added:` with the file and the key's comment.
>
> Nothing is printed when the setup recorded no files.
>
> If there is no record of the files, a `WARNING:` line says no keys are added back.

### 3. Compare the agent's keys with the ones the setup recorded

> [!WHY]
>
> This checks every key the setup recorded is back, and no other.

> [!NOTE]
>
> This compares fingerprints; the line `The agent has no identities.` has no fingerprint, so it is left out on both sides.
>
> If there is no record of the keys, this compares nothing and says so.

```powershell shell-windows
& {
    $held = "$env:TEMP\sshepherd-test-agent-keys.txt"
    if (-not (Test-Path $held)) { Write-Warning "$held is missing, so there is nothing to compare"; return }
    $recorded = @(Get-Content $held | ForEach-Object { ($_ -split ' ')[1] } | Where-Object { $_ -like 'SHA256:*' })
    $now = @(& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l | ForEach-Object { ($_ -split ' ')[1] } | Where-Object { $_ -like 'SHA256:*' })
    if ($recorded.Count -eq 0 -or $now.Count -eq 0) {
        $recorded | ForEach-Object { [pscustomobject]@{ InputObject = $_; SideIndicator = '<=' } }
        $now | ForEach-Object { [pscustomobject]@{ InputObject = $_; SideIndicator = '=>' } }
    } else {
        Compare-Object $recorded $now
    }
}
```

> [!WARNING]
>
> A line marked `=>` is a key the agent holds that the setup did not record, which this test did not add: note it in your report.
>
> It does not stop the teardown.
>
> A line marked `<=` is a fingerprint the setup recorded that the agent no longer holds.

> [!NOTE]
>
> When the agent holds every key the setup recorded, and no other, nothing is printed.

```text expected-result __unverified__
```

### 4. Only if step 3 printed a <= line: add back any key the agent no longer holds

> [!WHY]
>
> This adds back, from the private key file the setup recorded for its fingerprint, each recorded key the agent no longer holds.

> [!NOTE]
>
> Type each key's passphrase when asked, then run step 3 again.
>
> If there is no record of the keys or of their files, no keys are added and this says so.

```powershell shell-windows
& {
    $held = "$env:TEMP\sshepherd-test-agent-keys.txt"
    $files = "$env:TEMP\sshepherd-test-agent-key-files.txt"
    if (-not ((Test-Path $held) -and (Test-Path $files))) { Write-Warning "a record of the agent's keys or of their files is missing, so no keys are added back"; return }
    $recorded = @(Get-Content $files | ForEach-Object { $parts = $_ -split ' ', 2; [pscustomobject]@{ Fingerprint = $parts[0]; Private = $parts[1] } })
    $now = @(& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l | ForEach-Object { ($_ -split ' ')[1] } | Where-Object { $_ -like 'SHA256:*' })
    Get-Content $held | ForEach-Object { ($_ -split ' ')[1] } | Where-Object { $_ -like 'SHA256:*' -and $now -notcontains $_ } | ForEach-Object {
        $fingerprint = $_
        $private = $recorded | Where-Object Fingerprint -eq $fingerprint | Select-Object -First 1 -ExpandProperty Private
        if ($private) { & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $private } else { Write-Warning "no private key file is recorded for $fingerprint, so it is not added back" }
    }
}
```

> [!WARNING]
>
> If it warns that no private key file is recorded for a fingerprint, the teardown cannot add that key back: note the fingerprint in your report.

> [!EXPECTED]
>
> For each key the setup recorded that the agent no longer holds, a passphrase prompt naming its recorded file if the key has a passphrase, then a line starting `Identity added:` with the file and the key's comment.
>
> A `WARNING:` line names any fingerprint with no recorded file, or says a record is missing.

### 5. Delete both records

> [!WHY]
>
> The next setup that records the agent's keys needs them gone.

> [!WARNING]
>
> Delete them only once step 3 prints no `<=` line, other than any you noted in your report as having no recorded file.
>
> Until then, keep them: running this teardown again adds back the keys from the same list.

```powershell shell-windows
Remove-Item "$env:TEMP\sshepherd-test-agent-keys.txt", "$env:TEMP\sshepherd-test-agent-key-files.txt" -ErrorAction SilentlyContinue
```

```text expected-result __unverified__
```

### 6. Confirm both records are gone

> [!WHY]
>
> This checks that step 5 deleted them.

```powershell shell-windows
Test-Path "$env:TEMP\sshepherd-test-agent-keys.txt", "$env:TEMP\sshepherd-test-agent-key-files.txt"
```

```text expected-result __unverified__
False
False
```

### 7. Confirm the test key's files are gone

> [!WHY]
>
> This checks that step 1 deleted every test file.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-ra", "$HOME\.ssh\sshepherd-test-ra.pub"
```

```text expected-result __unverified__
False
False
```

### 8. Confirm the agent is running and starts at boot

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
