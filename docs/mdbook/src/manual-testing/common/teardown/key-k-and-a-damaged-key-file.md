# Key K And A Damaged Key File Teardown

> [!PURPOSE]
>
> Deletes the damaged file, takes the good test key out of the agent in case a failure added it, deletes its files, and checks they are gone.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Remove the test key and the damaged file

> [!WHY]
>
> This deletes what step 4 of the setup made, so your `.ssh` folder ends as it was.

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
        if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the test key can't be removed from it; run ``sshepherd start``, then this block again" }
        & "$openssh\ssh-add.exe" -d "$key.pub"
        $fingerprint = (& "$openssh\ssh-keygen.exe" -lf "$key.pub").Split(' ')[1]
        if ((& "$openssh\ssh-add.exe" -l) -match [regex]::Escape($fingerprint)) { throw "the agent still holds $fingerprint, so the key files were kept" }
    }
    Remove-Item $key, "$key.pub" -ErrorAction SilentlyContinue
}
```

> [!WARNING]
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

### 3. Confirm the test files are gone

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
