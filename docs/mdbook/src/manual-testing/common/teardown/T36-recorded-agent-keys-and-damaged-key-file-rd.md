# T36. Recorded Agent Keys And Damaged Key File RD Teardown

> [!PURPOSE]
>
> Deletes the damaged file `sshepherd-test-rd.pub`, then checks it is gone and the agent holds what it did before.
>
> It ends by checking that the machine is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Delete the damaged file

> [!WHY]
>
> This deletes the file step 3 of the setup made.

> [!NOTE]
>
> Files named `sshepherd-test-…` are only ever made by these tests.

```powershell shell-windows
Remove-Item "$HOME\.ssh\sshepherd-test-rd.pub" -ErrorAction SilentlyContinue
```

```text expected-result __unverified__
```

### 2. Confirm the file is gone

> [!WHY]
>
> This checks that step 1 deleted the file.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-rd.pub"
```

```text expected-result __unverified__
False
```

### 3. Confirm the agent holds what it did before

> [!WHY]
>
> This checks the agent against the list step 2 of the setup recorded.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result __unverified__
The agent has no identities.
```

### 4. Confirm the agent is running and starts at boot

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
