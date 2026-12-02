# Recorded Agent Keys And Added Key RK Teardown

> [!PURPOSE]
>
> Takes the test key `sshepherd-test-rk` out of the agent, in case the test failed before removing it, deletes its files, then checks the agent holds what it did before and the files are gone.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Remove the test key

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
    foreach ($key in "$HOME\.ssh\sshepherd-test-rk") {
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
> If it stopped because the agent is not running, do step 2, then run this step again.

> [!EXPECTED]
>
> One line from `ssh-add`, saying it removed the test key or could not remove it, or nothing if the test key's files are already gone.

### 2. Only if step 1 stopped because the agent is not running: start it

> [!WHY]
>
> Step 1 can take a key out only of a running agent.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm the agent holds what it did before

> [!WHY]
>
> This checks the agent against the list step 4 of the setup recorded.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!WARNING]
>
> If it lists a key the setup did not record, something other than this test added it while the test ran, since step 1 stops while the test key is still held: note which key it is in your report.

> [!EXPECTED]
>
> The same lines step 4 of the setup recorded.

### 4. Confirm the test key's files are gone

> [!WHY]
>
> This checks that step 1 deleted every test file.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-rk", "$HOME\.ssh\sshepherd-test-rk.pub"
```

```text expected-result __unverified__
False
False
```
