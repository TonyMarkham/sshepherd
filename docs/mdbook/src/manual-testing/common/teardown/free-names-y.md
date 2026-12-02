# Free Names Y Teardown

> [!PURPOSE]
>
> Takes any key a failure made under a `sshepherd-test-y` name out of the agent, deletes its files, and checks none of them is there.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Remove any key a failure made

> [!WHY]
>
> This deletes any key a failure made, so your `.ssh` folder ends as it was.

> [!NOTE]
>
> Run this in your test console.
>
> Files named `sshepherd-test-…` are only ever made by these tests.
>
> The Windows agent keeps its keys while it is stopped, so a key's files are deleted only once the agent is running and no longer holds that key; otherwise this stops with a message and deletes nothing more.
>
> The setup checked these names were free; a wrongly made key would be `sshepherd-test-y.pub` with `sshepherd-test-y.pub.pub` beside it, or `sshepherd-test-y` with `sshepherd-test-y.pub`, and this checks both, the first one first.

```powershell shell-windows
& {
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    foreach ($key in "$HOME\.ssh\sshepherd-test-y.pub", "$HOME\.ssh\sshepherd-test-y") {
        if (Test-Path "$key.pub") {
            if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the test keys can't be removed from it; run ``sshepherd start``, then this block again" }
            & "$openssh\ssh-add.exe" -d "$key.pub"
            $fingerprint = (& "$openssh\ssh-keygen.exe" -lf "$key.pub").Split(' ')[1]
            if ((& "$openssh\ssh-add.exe" -l) -match [regex]::Escape($fingerprint)) { throw "the agent still holds $fingerprint, so the files of $key were kept" }
            Remove-Item $key, "$key.pub" -ErrorAction SilentlyContinue
        }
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
> One line from `ssh-add` for each key a failure made, saying it removed the key or could not remove it.
>
> If nothing was made, nothing is printed.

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

### 3. Confirm none of the files is there

> [!WHY]
>
> This checks that step 1 deleted every test file.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-y", "$HOME\.ssh\sshepherd-test-y.pub", "$HOME\.ssh\sshepherd-test-y.pub.pub"
```

```text expected-result __unverified__
False
False
False
```
