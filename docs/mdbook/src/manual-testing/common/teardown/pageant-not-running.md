# Pageant Not Running Teardown

> [!PURPOSE]
>
> Quits the Pageant the test started, deletes the setup's record, and checks Pageant and its pipe are gone.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Quit Pageant

> [!WHY]
>
> The setup recorded that Pageant was not running before the test.

> [!NOTE]
>
> If there is no record, this quits nothing and says so.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-find-pageant.txt"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so Pageant is left as it is"; return }
    Get-Process pageant -ErrorAction SilentlyContinue | Stop-Process
    Remove-Item $record
}
```

> [!NOTE]
>
> If there is no record, it prints only a warning that the record is missing, and quits nothing.

```text expected-result __unverified__
```

### 2. Confirm Pageant is not running

> [!WHY]
>
> This checks step 1 quit it.

```powershell shell-windows
Get-Process pageant -ErrorAction SilentlyContinue
```

```text expected-result __unverified__
```

### 3. Confirm Pageant's pipe is gone

> [!WHY]
>
> Pageant's pipe goes when Pageant quits.

```powershell shell-windows
Get-ChildItem \\.\pipe\ | Where-Object Name -like 'pageant*'
```

```text expected-result __unverified__
```
