# T26. Recorded Agent Keys And Empty USERPROFILE Teardown

> [!PURPOSE]
>
> Points `USERPROFILE` back at the folder the setup saved, deletes the empty test folder, and checks both.
>
> It ends by checking that the machine is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Put USERPROFILE back and delete the test folder

> [!WHY]
>
> This undoes what step 3 of the setup changed.

> [!NOTE]
>
> Run this in your test console.
>
> The folder is deleted only if it is empty, as the setup made it, so nothing else in it is ever lost.
>
> Closing the console also puts `USERPROFILE` back, but leaves the folder.

```powershell shell-windows
& {
    $testHome = "$env:TEMP\sshepherd-test-home"
    if ($env:SSHEPHERD_TEST_USERPROFILE) {
        $env:USERPROFILE = $env:SSHEPHERD_TEST_USERPROFILE
        Remove-Item Env:SSHEPHERD_TEST_USERPROFILE
    } else {
        Write-Warning "SSHEPHERD_TEST_USERPROFILE is missing, so USERPROFILE was left as it is"
    }
    if ((Test-Path $testHome) -and -not (Get-ChildItem $testHome -Force)) { Remove-Item $testHome }
}
```

> [!NOTE]
>
> If there is no saved value, a warning says `SSHEPHERD_TEST_USERPROFILE` is missing, and `USERPROFILE` is left alone.

```text expected-result __unverified__
```

### 2. Confirm USERPROFILE is back

> [!WHY]
>
> This checks `USERPROFILE` against the folder step 3 of the setup printed after `saved:`.

```powershell shell-windows
$env:USERPROFILE
```

> [!EXPECTED]
>
> Your home folder, the folder the setup printed after `saved:`.

### 3. Confirm the test folder is gone

> [!WHY]
>
> This checks that step 1 deleted the folder the setup made.

```powershell shell-windows
Test-Path "$env:TEMP\sshepherd-test-home"
```

> [!WARNING]
>
> If it prints `True`, something was written into the test folder, so step 1 kept it: look at what is there before deleting it by hand.

```text expected-result __unverified__
False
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
