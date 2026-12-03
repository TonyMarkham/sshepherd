# T04. Keys L, M And O Teardown

> [!PURPOSE]
>
> Takes the test keys out of the agent and deletes their files, then checks the files are gone and the agent holds what it did before.
>
> It ends by checking that the machine is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Remove the test keys

> [!WHY]
>
> This takes out the keys step 3 of the setup made and added, so the agent, your `.ssh` folder and your temporary folder end as they were.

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
    foreach ($key in "$HOME\.ssh\sshepherd-test-l", "$HOME\.ssh\sshepherd-test-m", "$env:TEMP\sshepherd-test-o") {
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

```text expected-result
Could not remove identity "C:\Users\tony\.ssh\sshepherd-test-l.pub": agent refused operation
Identity removed: C:\Users\tony\.ssh\sshepherd-test-m.pub ED25519 (sshepherd test m)
Identity removed: C:\Users\tony\AppData\Local\Temp\sshepherd-test-o.pub ED25519 (sshepherd test o)
```

### 2. Confirm the test files are gone

> [!WHY]
>
> This checks that step 1 deleted every file the setup made.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-l", "$HOME\.ssh\sshepherd-test-l.pub", "$HOME\.ssh\sshepherd-test-m", "$HOME\.ssh\sshepherd-test-m.pub", "$env:TEMP\sshepherd-test-o", "$env:TEMP\sshepherd-test-o.pub"
```

```text expected-result
False
False
False
False
False
False
```

### 3. Confirm the agent holds what it did before

> [!WHY]
>
> This checks the agent against the list step 2 of the setup recorded.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result __unverified__
The agent has no identities.
```

### 4. Confirm the agent is running and starts at boot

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

```text expected-result
 Status StartType
 ------ ---------
Running Automatic
```
