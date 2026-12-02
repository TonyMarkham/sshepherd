# T52. Backed-Up SSH Config And Pageant Not Running Teardown

> [!PURPOSE]
>
> Quits the Pageant the test started, deletes its config file, puts `~/.ssh/config` back as the setup recorded it, and checks Pageant, `ssh`'s setting and the files.
>
> It ends by checking that the machine is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Quit Pageant and put ~/.ssh/config back

> [!WHY]
>
> This undoes the test's changes, and checks `~/.ssh/config` against the hash the setup recorded.

> [!NOTE]
>
> This quits only a Pageant whose command line names `sshepherd-test-pageant.conf`, the file the test starts Pageant with, so it never quits a Pageant of your own.
>
> It deletes `~/.ssh/config` only if the setup recorded `no-config`.
>
> If there is no record at all, this still quits the test's Pageant and deletes its config file, but leaves `~/.ssh/config` as it is and says so.

```powershell shell-windows
& {
    $ErrorActionPreference = 'Stop'
    $record = "$env:TEMP\sshepherd-test-pageant.txt"
    $config = "$HOME\.ssh\config"
    $backup = "$HOME\.ssh\config.sshepherd-test-backup"
    Get-CimInstance Win32_Process -Filter "Name = 'pageant.exe'" |
        Where-Object CommandLine -like '*sshepherd-test-pageant.conf*' |
        ForEach-Object { Stop-Process -Id $_.ProcessId }
    Remove-Item "$HOME\.ssh\sshepherd-test-pageant.conf" -ErrorAction SilentlyContinue
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so $config is left as it is"; return }
    $lines = @(Get-Content $record)
    if ($lines[0] -eq 'backed-up') {
        Move-Item $backup $config -Force
        $hashLine = $lines | Where-Object { $_ -like 'hash *' } | Select-Object -First 1
        if ($hashLine -eq "hash $((Get-FileHash $config).Hash)") { 'config is as it was' } else { Write-Warning "$config is not as the setup found it; note this in your report" }
    } elseif ($lines[0] -eq 'no-config') {
        if (Test-Path $config) { Remove-Item $config }
    } else {
        Write-Warning "$record says neither backed-up nor no-config, so $config is left as it is; note this in your report"
    }
    Remove-Item $record
}
```

> [!WARNING]
>
> If it prints a warning that the file is not as the setup found it, the test fails.

> [!NOTE]
>
> The box is what it prints if the setup printed `backed-up`: `~/.ssh/config` is back, with the same hash as the setup recorded.
>
> If the setup printed `no-config`, it prints nothing.
>
> If the record's first line is neither `backed-up` nor `no-config`, it prints a warning saying so, and leaves `~/.ssh/config` as it is.
>
> If there is no record, it prints only a warning that the record is missing, and leaves `~/.ssh/config` as it is.

```text expected-result __unverified__
config is as it was
```

### 2. Confirm Pageant is not running

> [!WHY]
>
> This checks step 1 quit the test's Pageant.

```powershell shell-windows
Get-Process pageant -ErrorAction SilentlyContinue
```

> [!WARNING]
>
> If this lists a Pageant, step 1 left it running, because there was no record or its command line does not name `sshepherd-test-pageant.conf`: quit it from its tray icon, then run this step again.

```text expected-result __unverified__
```

### 3. Confirm ssh no longer points at Pageant

> [!WHY]
>
> This checks `ssh` has no `IdentityAgent` setting again.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent'
```

```text expected-result __unverified__
```

### 4. Confirm Pageant's config file and the backup are gone

> [!WHY]
>
> This checks step 1 deleted the test's files.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-pageant.conf", "$HOME\.ssh\config.sshepherd-test-backup"
```

```text expected-result __unverified__
False
False
```

### 5. Confirm ~/.ssh/config is there only if it was before

> [!WHY]
>
> This checks the file ends as the setup found it.

```powershell shell-windows
Test-Path "$HOME\.ssh\config"
```

> [!NOTE]
>
> If the setup printed `backed-up`:

```text expected-result __unverified__
True
```

> [!NOTE]
>
> If the setup printed `no-config`:

```text expected-result __unverified__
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
