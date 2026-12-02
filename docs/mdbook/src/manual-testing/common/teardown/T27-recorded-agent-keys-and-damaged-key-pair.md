# T27. Recorded Agent Keys And Damaged Key Pair Teardown

> [!PURPOSE]
>
> Deletes the damaged key pair the setup made, and checks it is gone.
>
> It ends by checking that the machine is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Delete the damaged files

> [!WHY]
>
> This deletes what step 3 of the setup made; nothing was added to the agent.

> [!NOTE]
>
> Run this in your test console.
>
> Files named `sshepherd-test-…` are only ever made by these tests.

```powershell shell-windows
Remove-Item "$HOME\.ssh\sshepherd-test-add-damaged", "$HOME\.ssh\sshepherd-test-add-damaged.pub" -ErrorAction SilentlyContinue
```

```text expected-result __unverified__
```

### 2. Confirm the damaged files are gone

> [!WHY]
>
> This checks that step 1 deleted both files.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-add-damaged", "$HOME\.ssh\sshepherd-test-add-damaged.pub"
```

```text expected-result __unverified__
False
False
```

### 3. Confirm the agent is running and starts at boot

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
