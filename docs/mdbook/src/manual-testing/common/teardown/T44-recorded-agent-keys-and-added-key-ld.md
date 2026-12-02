# T44. Recorded Agent Keys And Added Key LD Teardown

> [!PURPOSE]
>
> Unlocks the agent if the test locked it, takes the test key `sshepherd-test-ld` out of the agent and deletes its files, then checks the files are gone and the agent holds what it did before.
>
> It ends by checking that the machine is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Check whether the agent is locked

> [!WHY]
>
> A locked agent lists no keys, so this shows whether step 2 is needed.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!NOTE]
>
> The agent is locked when the setup added the test key and this lists no line for `sshepherd test ld`.

> [!EXPECTED]
>
> The lines step 2 of the setup recorded, plus one ending `sshepherd test ld (ED25519)`.
>
> If the setup recorded `The agent has no identities.`, the test key's line is the only output.

### 2. Only if step 1 found the agent locked: unlock it

> [!WHY]
>
> The test key can only be taken out of an unlocked agent.

> [!NOTE]
>
> Skip this step when step 1 listed `sshepherd test ld`, or the setup never added it.
>
> This unlocks the agent with Windows' own `ssh-add`: type the first passphrase you typed, `sshepherd-test-one`, at its prompt; what you type does not show.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -X
```

> [!NOTE]
>
> The prompt ends with a space and waits on the same line.

```text expected-result __unverified__
Enter lock password: 
Agent unlocked.
```

### 3. Remove the test key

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
    foreach ($key in "$HOME\.ssh\sshepherd-test-ld") {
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

### 4. Confirm the test key's files are gone

> [!WHY]
>
> This checks that step 3 deleted every test file.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-ld", "$HOME\.ssh\sshepherd-test-ld.pub"
```

```text expected-result __unverified__
False
False
```

### 5. Confirm the agent holds what it did before

> [!WHY]
>
> This checks the agent against the list step 2 of the setup recorded.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!WARNING]
>
> If it lists a key the setup did not record, something other than this test added it while the test ran, since step 3 stops while the test key is still held: note which key it is in your report.

> [!EXPECTED]
>
> The same lines step 2 of the setup recorded.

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
