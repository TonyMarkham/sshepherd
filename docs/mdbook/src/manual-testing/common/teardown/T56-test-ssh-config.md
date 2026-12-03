# T56. Test SSH Config Teardown

> [!PURPOSE]
>
> Puts `~/.ssh/config` back as the setup recorded it, deleting the test file, takes `SSH_AUTH_SOCK` out of the test console, and checks `ssh`'s setting, the files and the agent.
>
> It ends by checking that the machine is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Put ~/.ssh/config back

> [!WHY]
>
> This undoes the test's changes, and checks `~/.ssh/config` against the hash the setup recorded.

> [!NOTE]
>
> It deletes `~/.ssh/config`, the test file, only if the setup recorded `backed-up` or `no-config`.
>
> If there is no record at all, it leaves `~/.ssh/config` as it is and says so.

```powershell shell-windows
& {
    $ErrorActionPreference = 'Stop'
    $record = "$env:TEMP\sshepherd-test-config.txt"
    $config = "$HOME\.ssh\config"
    $backup = "$HOME\.ssh\config.sshepherd-test-backup"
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

### 2. Take SSH_AUTH_SOCK out of this console

> [!WHY]
>
> A test can point `SSH_AUTH_SOCK` at the test pipe in this console, and the baseline has it unset.

> [!NOTE]
>
> Run this in your test console.
>
> If the test did not set it, this changes nothing.

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK -ErrorAction SilentlyContinue
"SSH_AUTH_SOCK=$env:SSH_AUTH_SOCK"
```

```text expected-result __unverified__
SSH_AUTH_SOCK=
```

### 3. Confirm ssh has no sshepherd setting

> [!WHY]
>
> This checks `ssh` no longer reads the test file's `IdentityAgent` line.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent'
```

> [!NOTE]
>
> If your own `~/.ssh/config` has an `IdentityAgent` line before any `Host` line, this prints it.

```text expected-result __unverified__
```

### 4. Confirm the backup is gone

> [!WHY]
>
> This checks step 1 moved the backup back.

```powershell shell-windows
Test-Path "$HOME\.ssh\config.sshepherd-test-backup"
```

```text expected-result __unverified__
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
