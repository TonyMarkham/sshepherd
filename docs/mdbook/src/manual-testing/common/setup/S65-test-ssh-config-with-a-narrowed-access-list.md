# S65. Test SSH Config With A Narrowed Access List Setup

> [!PURPOSE]
>
> Checks the console is not elevated, takes `SSH_AUTH_SOCK` out of it, checks no program serves the test pipe, then moves your `~/.ssh/config` aside and puts a two-line test file in its place, whose access list gives only your account and SYSTEM access and inherits nothing from the `.ssh` folder.

### 1. Check this console is not elevated

> [!WHY]
>
> The test runs from an ordinary console, one opened without **Run as administrator**.

```powershell shell-windows
([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
```

> [!WARNING]
>
> If it prints `True`, close this console, open an ordinary one, and start this setup again.
>
> Do not go on until it prints `False`.

```text expected-result __unverified__
False
```

### 2. Let this console run the build as sshepherd

> [!WHY]
>
> The test types `sshepherd`, which a new console does not know.

> [!NOTE]
>
> Run this at the root of the sshepherd repository, the folder you built in [00. Before You Start](../../00-before-you-start/00-before-you-start.md).

```powershell shell-windows
Set-Alias sshepherd (Resolve-Path .\target\release\sshepherd.exe)
```

> [!WARNING]
>
> If it prints an error, this console is not at the root of the repository: change to it, then run this step again.

```text expected-result __unverified__
```

### 3. Take SSH_AUTH_SOCK out of this console

> [!WHY]
>
> The test starts with `ssh` finding the agent by its usual pipe, and sets `SSH_AUTH_SOCK` itself.

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK -ErrorAction SilentlyContinue
"SSH_AUTH_SOCK=$env:SSH_AUTH_SOCK"
```

```text expected-result __unverified__
SSH_AUTH_SOCK=
```

### 4. Check that no program serves the test pipe

> [!WHY]
>
> The test points `SSH_AUTH_SOCK` at a pipe nobody serves.

```powershell shell-windows
Test-Path \\.\pipe\sshepherd-test-nothing
```

> [!WARNING]
>
> If it prints `True`, a program serves that pipe: quit that program, then check again.
>
> Do not go on until it prints `False`.

```text expected-result __unverified__
False
```

### 5. Move ~/.ssh/config aside and write the test file

> [!WHY]
>
> The test changes `~/.ssh/config`, so it works on a test file, and the teardown puts yours back from this backup and checks it against this hash.

> [!NOTE]
>
> This stops with an error, and changes nothing, if a record or backup from an earlier run is still there, or if you have no `.ssh` folder.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-config.txt"
    $config = "$HOME\.ssh\config"
    $backup = "$HOME\.ssh\config.sshepherd-test-backup"
    if ((Test-Path $record) -or (Test-Path $backup)) { throw "a record or backup from an earlier run of a config test is left; run its teardown first" }
    if (-not (Test-Path "$HOME\.ssh")) { throw "there is no $HOME\.ssh folder; make it, then run this setup again" }
    if (Test-Path $config) {
        'backed-up', "hash $((Get-FileHash $config).Hash)" | Set-Content $record
        Move-Item $config $backup
    } else {
        'no-config' | Set-Content $record
    }
    'Host sshepherd-test.invalid', '    User sshepherd-test' | Set-Content $config
    Get-Content $record
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-config.txt` or `sshepherd-test-backup` is there, run the [T56. Test SSH Config Teardown](../teardown/T56-test-ssh-config.md), then start this setup again.

> [!NOTE]
>
> Which result you see depends on whether you have a `~/.ssh/config`.
>
> If you have none, it prints `no-config`.
>
> If you have one, it prints `backed-up` and, on a second line, `hash ` followed by the file's SHA-256 hash, 64 hexadecimal digits.

> [!EXPECTED]
>
> One of the two results the note above describes.

### 6. Narrow the test file's access list

> [!WHY]
>
> The test checks `config` keeps an access list that differs from the one a new file in the `.ssh` folder gets, so this one gives only your account and SYSTEM full control, and inherits nothing from the folder.

```powershell shell-windows
& {
    $me = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
    icacls "$HOME\.ssh\config" /inheritance:r /grant:r "*${me}:F" '*S-1-5-18:F'
}
```

> [!EXPECTED]
>
> Two lines.
>
> The first is `processed file: ` followed by the full path of your `~/.ssh/config`, such as `C:\Users\` followed by your user name and `\.ssh\config`.
>
> The second is `Successfully processed 1 files; Failed processing 0 files`.

### 7. Check ssh reads the test file and has no IdentityAgent setting

> [!WHY]
>
> The test starts with `ssh` reading the narrowed test file and finding the agent by its usual pipe.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent'
```

> [!WARNING]
>
> If it prints an `identityagent` line, the machine-wide file `C:\ProgramData\ssh\ssh_config` sets one, and the test's results differ: note this in your report.
>
> If it prints `Bad owner or permissions`, `ssh` refuses the narrowed file: note this in your report, and run the [T56. Test SSH Config Teardown](../teardown/T56-test-ssh-config.md).

```text expected-result __unverified__
```
