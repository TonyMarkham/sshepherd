# Recorded Default Agent And Key G Teardown

> [!PURPOSE]
>
> Puts back the agent's state and startup type that the setup recorded, takes the test key `sshepherd-test-g` out of the agent and deletes its files, checks the agent holds what it did before, then gets `SSH_AUTH_SOCK` back and checks it.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Put back the agent's state and startup type

> [!WHY]
>
> This undoes what the setup and the test changed, and removes the record so the next setup can write its own.

> [!WARNING]
>
> In an ordinary console the service commands fail, such as `Set-Service` with `Access is denied`, and nothing is put back.
>
> If you decline the UAC prompt, nothing is put back, so do not run any other test until you have run this in a console opened with **Run as administrator**.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Open a PowerShell 7 console with **Run as administrator**, approve the UAC prompt, and run this there.
> >
> > It does not use `sshepherd`, so that console needs no alias.
>
> ```powershell shell-windows
> & {
>     $ErrorActionPreference = 'Stop'
>     $record = "$env:TEMP\sshepherd-test-agent.txt"
>     if (-not (Test-Path $record)) { Write-Warning "$record is missing, so there is nothing to put back"; return }
>     $status, $startType = (Get-Content $record -TotalCount 1) -split ' '
>     if ($status -eq 'Running') {
>         Set-Service ssh-agent -StartupType Manual
>         Start-Service ssh-agent
>     } else {
>         Stop-Service ssh-agent
>     }
>     Set-Service ssh-agent -StartupType $startType
>     Remove-Item $record
> }
> ```
>
> > [!NOTE]
> >
> > If there is no record, a `WARNING:` line says so.
> >
> > If the agent takes a moment to start or stop, PowerShell prints a `WARNING: Waiting for service …` line.
>
> ```text expected-result __unverified__
> ```

### 2. Confirm the agent is back as it was

> [!WHY]
>
> This checks the agent against the line step 7 of the setup printed.

> [!NOTE]
>
> Run this in the same **Run as administrator** console as step 1.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> If the setup printed a different line, the table shows that state instead.

> [!WARNING]
>
> If the table does not match the line the setup printed, step 1 did not take effect: run step 1 again in this console.
>
> Do not go on until it matches.

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```

### 3. Close the administrator console

> [!WHY]
>
> The tests run in your ordinary test console, not one with administrator rights.

> [!EXPECTED]
>
> The administrator console closes, and your test console is the one left open.

### 4. Remove the test key from the agent and delete its files

> [!WHY]
>
> This takes out the key step 8 of the setup made and added, so the agent and your `.ssh` folder end as they were.

> [!NOTE]
>
> Run this back in your test console.
>
> Files named `sshepherd-test-…` are only ever made by these tests.
>
> The Windows agent keeps its keys while it is stopped, so the files are deleted only once the agent is running and no longer holds the key; otherwise this stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-g"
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
> If it stopped with `the agent still holds …`, note that as a failure in your report, then run this step again.
>
> If it stopped because the agent is not running, do step 5, then run this step again.

> [!EXPECTED]
>
> `ssh-add` prints one line starting `Identity removed:` that names the test key, or, if the agent did not hold it, a line saying it could not remove it.
>
> If the key files were already gone, nothing is printed.

### 5. Only if step 4 stopped because the agent is not running: start it

> [!WHY]
>
> Step 4 can take the key out only of a running agent.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### 6. Confirm the agent holds what it did before

> [!WHY]
>
> This checks the agent against the list step 6 of the setup recorded.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!WARNING]
>
> If it lists a key the setup did not record, something other than this test added it while the test ran, since step 4 stops while the test key is still held: note which key it is in your report.

> [!EXPECTED]
>
> The same lines step 6 of the setup recorded.

### 7. Confirm the test key's files are gone

> [!WHY]
>
> This checks that step 4 deleted both of the test key's files.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-g", "$HOME\.ssh\sshepherd-test-g.pub"
```

```text expected-result __unverified__
False
False
```

### 8. Close the test console

> [!WHY]
>
> Step 4 of the setup removed `SSH_AUTH_SOCK` from this console only, and only a new console gets it back.

> [!EXPECTED]
>
> The console window closes.

### 9. Check SSH_AUTH_SOCK in a new console

> [!WHY]
>
> This checks that `SSH_AUTH_SOCK` is back to what step 3 of the setup recorded.

> [!NOTE]
>
> Open a new PowerShell 7 console, not one opened with **Run as administrator**, and run this there.
>
> This is now your test console, so give it the `sshepherd` alias again, as step 2 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md) does.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

If step 3 of the setup printed nothing:

```text expected-result __unverified__
```

If step 3 of the setup printed a path:

> [!EXPECTED]
>
> The same path.
