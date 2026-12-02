# S56. Backed-Up SSH Config And Pageant Not Running Setup

> [!PURPOSE]
>
> Checks the console is not elevated, then backs up `~/.ssh/config` and checks Pageant is not running.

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

### 3. Back up ~/.ssh/config and check Pageant is not running

> [!WHY]
>
> The teardown puts `~/.ssh/config` back from this backup and checks it against this hash.

> [!NOTE]
>
> The teardown quits only a Pageant whose command line names `sshepherd-test-pageant.conf`, the file the test starts Pageant with.
>
> This stops with an error, and changes nothing, if a record or backup from an earlier run is still there, or if Pageant is already running.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-pageant.txt"
    $config = "$HOME\.ssh\config"
    $backup = "$HOME\.ssh\config.sshepherd-test-backup"
    if ((Test-Path $record) -or (Test-Path $backup) -or (Test-Path "$HOME\.ssh\sshepherd-test-pageant.conf")) { throw "a record from an earlier run of a Pageant test is left; run its teardown first" }
    if (Get-Process pageant -ErrorAction SilentlyContinue) { throw "Pageant is already running; quit it from its tray icon, then run the setup again" }
    if (Test-Path $config) {
        Copy-Item $config $backup
        'backed-up', "hash $((Get-FileHash $config).Hash)" | Set-Content $record
    } else {
        'no-config' | Set-Content $record
    }
    Get-Content $record
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-pageant.txt` or `sshepherd-test-backup` or `sshepherd-test-pageant.conf` is there, run the [T52. Backed-Up SSH Config And Pageant Not Running Teardown](../teardown/T52-backed-up-ssh-config-and-pageant-not-running.md), then start this setup again.

> [!NOTE]
>
> Which result you see depends on whether you have a `~/.ssh/config`.
>
> If you have none, it prints the box below.

```text expected-result __unverified__
no-config
```

> [!EXPECTED]
>
> If you have a `~/.ssh/config`, now copied to `config.sshepherd-test-backup` beside it: two lines, `backed-up`, then `hash` and the file's hash, which is your own.
