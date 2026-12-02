# Recorded Agent And Added Key R Teardown

> [!PURPOSE]
>
> Starts the agent if the test left it stopped, deletes the setup's record and checks the agent, then takes the test key `sshepherd-test-r` out of the agent, deletes its files, and checks the agent's keys and the files.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Start the agent and delete the record

> [!WHY]
>
> This puts the agent back to running, as the setup recorded it, before the test key is removed from it, and removes the record so the next setup can write its own.

> [!NOTE]
>
> Run this in your test console.
>
> The test never changes the startup type, so this needs no administrator rights.

> [!WARNING]
>
> If it stops because the startup type is not Automatic, the record belongs to another test that changed it: leave the record, run the teardown of the last test whose teardown you did not finish, then run this step again.

```powershell shell-windows
& {
    $ErrorActionPreference = 'Stop'
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so there is nothing to put back"; return }
    if ("$((Get-Service ssh-agent).StartType)" -ne 'Automatic') { throw "the startup type is not Automatic, so $record is another test's: leave it, and run the teardown of the last test whose teardown you did not finish" }
    if ((Get-Service ssh-agent).Status -ne 'Running') { Start-Service ssh-agent }
    Remove-Item $record
}
```

> [!NOTE]
>
> If there is no record, a `WARNING:` line says so.
>
> If the agent takes a moment to start, PowerShell prints a `WARNING: Waiting for service …` line.

```text expected-result __unverified__
```

### 2. Confirm the agent is back as it was

> [!WHY]
>
> This checks that the agent is running and starts at boot, as the setup recorded.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```

### 3. Remove the test key

> [!WHY]
>
> This takes the test key out of the agent and deletes its files, so the agent and your `.ssh` folder end as they were.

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
    foreach ($key in "$HOME\.ssh\sshepherd-test-r") {
        if (Test-Path "$key.pub") {
            if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the test keys can't be removed from it; run ``sshepherd start``, then this block again" }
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
> If it stopped because the agent is not running, do step 4, then run this step again.

> [!EXPECTED]
>
> One line from `ssh-add`, saying it removed the test key or could not remove it, or nothing if the test key's files are already gone.

### 4. Only if step 3 stopped because the agent is not running: start it

> [!WHY]
>
> Step 3 can take a key out only of a running agent.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### 5. Confirm the agent holds what it did before

> [!WHY]
>
> This checks the agent against the list step 4 of the setup recorded.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!WARNING]
>
> If it lists a key the setup did not record, something other than this test added it while the test ran, since step 3 stops while the test key is still held: note which key it is in your report.

> [!EXPECTED]
>
> The same lines step 4 of the setup recorded.

### 6. Confirm the test key's files are gone

> [!WHY]
>
> This checks that step 3 deleted every test file.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-r", "$HOME\.ssh\sshepherd-test-r.pub"
```

```text expected-result __unverified__
False
False
```
