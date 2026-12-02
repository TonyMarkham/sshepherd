# T25. Recorded Agent Keys And Standard Key Files Teardown

> [!PURPOSE]
>
> Takes out of the agent only the standard keys it did not hold when the setup ran, deletes the record, and checks the agent and the record.
>
> Your key files are not touched.
>
> It ends by checking that the machine is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. List the standard keys the teardown would take out

> [!WHY]
>
> The record may be from an earlier run, so this shows what step 2 would take out before you choose.

> [!CAUTION]
>
> This teardown goes by the record the setup made.
>
> If that record is from an earlier run whose teardown you did not finish, a standard key you have added to the agent yourself since then is not in it, and step 2 would take that key out of the agent too.
>
> Your key files are never touched, but you would have to add the key again.

> [!NOTE]
>
> Run this in your test console.
>
> This changes nothing.
>
> The agent must be running for the list to be complete, so if it is not running, this stops with a message and lists nothing.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-standard-keys.txt"
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so no keys are listed"; return }
    if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so what it holds can't be listed" }
    $before = Get-Content $record
    $now = & "$openssh\ssh-add.exe" -l
    foreach ($name in 'id_ed25519', 'id_ecdsa', 'id_rsa') {
        $public = "$HOME\.ssh\$name.pub"
        if (-not (Test-Path $public)) { continue }
        $fingerprint = (& "$openssh\ssh-keygen.exe" -lf $public).Split(' ')[1]
        if (($now -match [regex]::Escape($fingerprint)) -and -not ($before -match [regex]::Escape($fingerprint))) { "$name $fingerprint" }
    }
}
```

> [!WARNING]
>
> If it printed only the warning that the record is missing, there is nothing to take out: skip to step 4.
>
> If it stopped with `the agent is not running …`, go on: the last step checks the agent, and says what to do.

> [!EXPECTED]
>
> One line for each standard key the agent holds that it did not hold when the setup ran, its file name and its fingerprint, or nothing when there is none.

### 2. Take the listed keys out of the agent and delete the record

> [!WHY]
>
> This takes out only the standard keys the test added, so the agent ends as it was.

> [!IMPORTANT]
>
> Run this only if every fingerprint step 1 listed is one you noted on an `added` line in step 1 of the test, or step 1 listed nothing.
>
> If it listed a key that step 1 of the test did not add, skip this step and do step 3 instead.

> [!NOTE]
>
> The Windows agent keeps its keys while it is stopped, so this deletes the record only once the agent is running and no longer holds any standard key the setup did not record; otherwise it stops with a message and keeps the record.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-standard-keys.txt"
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so no keys were taken out"; return }
    if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the record was kept" }
    $before = Get-Content $record
    foreach ($name in 'id_ed25519', 'id_ecdsa', 'id_rsa') {
        $public = "$HOME\.ssh\$name.pub"
        if (-not (Test-Path $public)) { continue }
        $fingerprint = (& "$openssh\ssh-keygen.exe" -lf $public).Split(' ')[1]
        if ($before -match [regex]::Escape($fingerprint)) { continue }
        & "$openssh\ssh-add.exe" -d $public
        if ((& "$openssh\ssh-add.exe" -l) -match [regex]::Escape($fingerprint)) { throw "the agent still holds $fingerprint, so the record was kept" }
    }
    Remove-Item $record
}
```

> [!WARNING]
>
> If it stopped with `the agent is not running …`, go on: the last step checks the agent, and says what to do.

> [!EXPECTED]
>
> One line from `ssh-add` for each of your standard keys that the setup did not record: that it removed the key, for each key step 1 listed, or that it could not remove it, for a key the agent does not hold.

### 3. Only if step 1 listed a key step 1 of the test did not add: delete only the record

> [!WHY]
>
> This keeps in the agent a key you added yourself, and deletes only the record.

```powershell shell-windows
Remove-Item "$env:TEMP\sshepherd-test-standard-keys.txt"
```

```text expected-result __unverified__
```

### 4. Confirm the agent holds what it did before

> [!WHY]
>
> This checks the agent against the list step 3 of the setup recorded.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!WARNING]
>
> If it lists a key the setup did not record that is not one you chose to keep, something other than this test added it while the test ran: note which key it is in your report.

> [!EXPECTED]
>
> The same lines step 3 of the setup recorded, plus any key you chose to keep in the agent.

### 5. Confirm the record is gone

> [!WHY]
>
> The next run of this setup stops if the record is still there.

```powershell shell-windows
Test-Path "$env:TEMP\sshepherd-test-standard-keys.txt"
```

```text expected-result __unverified__
False
```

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
