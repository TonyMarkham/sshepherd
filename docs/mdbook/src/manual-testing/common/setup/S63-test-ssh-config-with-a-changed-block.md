# S63. Test SSH Config With A Changed Block Setup

> [!PURPOSE]
>
> Checks the console is not elevated, takes `SSH_AUTH_SOCK` out of it, then moves your `~/.ssh/config` aside and puts a test file in its place whose sshepherd block names another pipe, between lines of the test's own.

### 1. Check this console is not elevated

> [!WHY]
>
> The tests run from an ordinary console, one opened without **Run as administrator**.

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
> The test starts with only the changed block deciding where `ssh` looks.

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK -ErrorAction SilentlyContinue
"SSH_AUTH_SOCK=$env:SSH_AUTH_SOCK"
```

```text expected-result __unverified__
SSH_AUTH_SOCK=
```

### 4. Move ~/.ssh/config aside and write the test file

> [!WHY]
>
> The test runs `config` on a file whose block someone changed by hand, and the teardown puts yours back from this backup and checks it against this hash.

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
    '# sshepherd-test: a line before the block', '# sshepherd: start of managed block', 'IdentityAgent //./pipe/sshepherd-test-nothing', '# sshepherd: end of managed block', '', 'Host sshepherd-test.invalid', '    User sshepherd-test' | Set-Content $config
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

### 5. Check ssh uses the changed block

> [!WHY]
>
> This checks the test file's changed block is what `ssh` reads, so `ssh` won't find the agent.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent'
```

```text expected-result __unverified__
identityagent //./pipe/sshepherd-test-nothing
```
