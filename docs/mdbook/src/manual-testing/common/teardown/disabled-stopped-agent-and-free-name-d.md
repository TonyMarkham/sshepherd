# Disabled Stopped Agent And Free Name D Teardown

> [!PURPOSE]
>
> Puts back the agent's state and startup type that the setup recorded, deletes the record and checks the agent, then takes the key `sshepherd-test-d` out of the agent and deletes its files, in case `keys add-new` made it despite the error, and checks they are gone.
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
> This checks the agent against the line step 3 of the setup printed.

> [!NOTE]
>
> Run this in the same **Run as administrator** console as step 1.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> If the setup printed a different line, the table shows that state instead.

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

### 4. Remove the test key

> [!WHY]
>
> This takes the key out of the agent and deletes its files, in case `keys add-new` made it despite the error.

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
    foreach ($key in "$HOME\.ssh\sshepherd-test-d") {
        if (Test-Path "$key.pub") {
            if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the test keys can't be removed from it; run step 1 of this teardown in a Run as administrator console, then this block again" }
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
> If it stopped because the agent is not running, step 1 has not put the agent back yet, and `sshepherd start` would fail while the agent is still disabled: run step 1 in a **Run as administrator** console, check with step 2 there that the agent is back as the setup recorded, then run this step again in your test console.

> [!NOTE]
>
> When there is no test key, which is what a pass leaves, this prints nothing.

> [!EXPECTED]
>
> When there is a test key and the block does not stop, the only line it prints is `ssh-add` saying it removed the key, or that it could not.

### 5. Confirm no test key is left

> [!WHY]
>
> This checks that step 4 deleted every test file.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-d", "$HOME\.ssh\sshepherd-test-d.pub"
```

```text expected-result __unverified__
False
False
```
