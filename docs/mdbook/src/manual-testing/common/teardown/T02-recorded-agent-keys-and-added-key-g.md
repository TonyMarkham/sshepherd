# T02. Recorded Agent Keys And Added Key G Teardown

> [!PURPOSE]
>
> Makes the agent start at boot and starts it, takes the test key `sshepherd-test-g` out of the agent and deletes its files, then checks the agent holds what it did before, the files are gone and the agent is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Make the agent start at boot, and start it

> [!WHY]
>
> The setup or the test can change the agent's startup type and stop it, and the baseline has it running and starting at boot.

> [!NOTE]
>
> Setting a startup type the agent already has, or starting a running agent, does nothing.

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
> Set-Service ssh-agent -StartupType Automatic
> Start-Service ssh-agent
> ```
>
> > [!NOTE]
> >
> > If the agent takes a moment to start, PowerShell prints a `WARNING: Waiting for service …` line.
>
> ```text expected-result __unverified__
> ```

### 2. Close the administrator console

> [!WHY]
>
> The tests run in your ordinary test console, not one with administrator rights.

> [!EXPECTED]
>
> The administrator console closes, and your test console is the one left open.

### 3. Remove the test key from the agent and delete its files

> [!WHY]
>
> This takes out the key step 4 of the setup made and added, so the agent and your `.ssh` folder end as they were.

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
> If it stopped with `the agent still holds …`, note that as a failure in your report, then run this step again.
>
> If it stopped with `the agent is not running …`, step 1 did not start the agent: go on, and the last step says what to do.

> [!EXPECTED]
>
> `ssh-add` prints one line starting `Identity removed:` that names the test key, or, if the agent did not hold it, a line saying it could not remove it.
>
> If the key files were already gone, nothing is printed.

### 4. Confirm the agent holds what it did before

> [!WHY]
>
> This checks the agent against the list step 3 of the setup recorded.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!WARNING]
>
> If it lists a key the setup did not record, something other than this test added it while the test ran, since step 3 stops while the test key is still held: note which key it is in your report.

> [!EXPECTED]
>
> The same lines step 3 of the setup recorded.

### 5. Confirm the test key's files are gone

> [!WHY]
>
> This checks that step 3 deleted both of the test key's files.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-g", "$HOME\.ssh\sshepherd-test-g.pub"
```

```text expected-result __unverified__
False
False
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
