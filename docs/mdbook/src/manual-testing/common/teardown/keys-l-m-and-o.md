# Keys L, M And O Teardown

> [!PURPOSE]
>
> Takes the test keys out of the agent and deletes their files, then checks the files are gone and the agent holds what it did before.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Remove the test keys

> [!WHY]
>
> This takes out the keys step 5 of the setup made and added, so the agent, your `.ssh` folder and your temporary folder end as they were.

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
> One line from `ssh-add` for each test key whose files are still there: that it removed `sshepherd-test-m` and `sshepherd-test-o`, and that it could not remove `sshepherd-test-l`, which was never added.
>
> Nothing is printed for a key whose files are already gone.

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

### 3. Confirm the test files are gone

> [!WHY]
>
> This checks that step 1 deleted every file the setup made.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-l", "$HOME\.ssh\sshepherd-test-l.pub", "$HOME\.ssh\sshepherd-test-m", "$HOME\.ssh\sshepherd-test-m.pub", "$env:TEMP\sshepherd-test-o", "$env:TEMP\sshepherd-test-o.pub"
```

```text expected-result __unverified__
False
False
False
False
False
False
```

### 4. Confirm the agent holds what it did before

> [!WHY]
>
> This checks the agent against the list step 4 of the setup recorded.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines step 4 of the setup recorded.
