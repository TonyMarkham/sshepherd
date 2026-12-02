# T23. Recorded Agent Keys And Key S Teardown

> [!PURPOSE]
>
> Removes `SSH_AUTH_SOCK` if the test left it set, takes the test key `sshepherd-test-s` out of the agent and deletes its files, then checks the agent, the files and the variable.
>
> It ends by checking that the machine is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Remove SSH_AUTH_SOCK

> [!WHY]
>
> The test points `SSH_AUTH_SOCK` at a pipe where no agent is; removing it lets Windows' `ssh-add` reach the Windows agent again.

> [!NOTE]
>
> Run this in your test console.
>
> If the test already removed it, this changes nothing.

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK -ErrorAction SilentlyContinue
```

```text expected-result __unverified__
```

### 2. Remove the test key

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
    foreach ($key in "$HOME\.ssh\sshepherd-test-s") {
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

### 3. Confirm the agent holds what it did before

> [!WHY]
>
> This checks the agent against the list step 2 of the setup recorded.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!WARNING]
>
> If it lists a key the setup did not record, something other than this test added it while the test ran, since step 2 stops while the test key is still held: note which key it is in your report.

> [!EXPECTED]
>
> The same lines step 2 of the setup recorded.

### 4. Confirm the test key's files are gone

> [!WHY]
>
> This checks that step 2 deleted every test file.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-s", "$HOME\.ssh\sshepherd-test-s.pub"
```

```text expected-result __unverified__
False
False
```

### 5. Confirm SSH_AUTH_SOCK is gone

> [!WHY]
>
> This checks that `SSH_AUTH_SOCK` is not set in this console, as the baseline has it.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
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
