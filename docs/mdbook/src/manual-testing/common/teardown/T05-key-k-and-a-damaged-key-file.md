# T05. Key K And A Damaged Key File Teardown

> [!PURPOSE]
>
> Deletes the damaged file, takes the good test key out of the agent in case a failure added it, deletes its files, and checks they are gone.
>
> It ends by checking that the machine is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Remove the test key and the damaged file

> [!WHY]
>
> This deletes what step 2 of the setup made, so your `.ssh` folder ends as it was.

> [!NOTE]
>
> Run this in your test console.
>
> Files named `sshepherd-test-…` are only ever made by these tests.
>
> The Windows agent keeps its keys while it is stopped, so the good key's files are deleted only once the agent is running and no longer holds the key; otherwise this stops with a message and keeps them.

```powershell shell-windows
& {
    Remove-Item "$HOME\.ssh\sshepherd-test-bad.pub" -ErrorAction SilentlyContinue
    $key = "$HOME\.ssh\sshepherd-test-k"
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    if (Test-Path "$key.pub") {
        if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the key files were kept" }
        & "$openssh\ssh-add.exe" -d "$key.pub"
        $fingerprint = (& "$openssh\ssh-keygen.exe" -lf "$key.pub").Split(' ')[1]
        if ((& "$openssh\ssh-add.exe" -l) -match [regex]::Escape($fingerprint)) { throw "the agent still holds $fingerprint, so the key files were kept" }
    }
    Remove-Item $key, "$key.pub" -ErrorAction SilentlyContinue
}
```

> [!WARNING]
>
> If it stopped with `the agent is not running …`, go on: the last step checks the agent, and says what to do.

> [!EXPECTED]
>
> One line from `ssh-add`, saying it removed the test key or could not remove it, or nothing if the test key's files are already gone.

### 2. Confirm the test files are gone

> [!WHY]
>
> This checks that step 1 deleted every file the setup made.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-k", "$HOME\.ssh\sshepherd-test-k.pub", "$HOME\.ssh\sshepherd-test-bad.pub"
```

```text expected-result __unverified__
False
False
False
```

### 3. Confirm the agent is running and starts at boot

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
