# Backed-Up SSH Config And Pageant Not Running Setup

> [!PURPOSE]
>
> Checks the console, that no other SSH agent is running, and that `ssh` in this console uses the Windows agent, then backs up `~/.ssh/config` and records its hash, or that there is none, and checks Pageant is not running.

### 1. Check you have PuTTY 0.75 or later

> [!WHY]
>
> This test is optional, and needs PuTTY 0.75 or later: earlier versions serve no pipe.

> [!WARNING]
>
> If you don't have PuTTY, skip this test: go on to [05. SSH_AUTH_SOCK Points At Nothing](../../14-other-agents/05-ssh-auth-sock-points-at-nothing.md).

> [!EXPECTED]
>
> You have PuTTY 0.75 or later, with `pageant.exe` in `C:\Program Files\PuTTY`, where PuTTY's installer puts it.

### 2. Check that 01. Report A Running Agent and 03. Find Pageant have passed

> [!WHY]
>
> This test builds on both: the first shows what `status` prints with no other agent, and the second that `status` finds Pageant.

> [!WARNING]
>
> If either did not pass, skip this test and note in your report why: nothing has been changed yet, so there is nothing to tear down.

> [!EXPECTED]
>
> Your report records [01. Report A Running Agent](../../01-status/01-report-a-running-agent.md) and [03. Find Pageant](../../14-other-agents/03-find-pageant.md) as passed.

### 3. Check this console is not elevated

> [!WHY]
>
> The tests run from an ordinary console, one opened without **Run as administrator**.

```powershell shell-windows
([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
```

> [!WARNING]
>
> If it prints `True`, close this console, open an ordinary one, change to the root of the repository, set the `sshepherd` alias as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) says, and check again.
>
> Do not go on until it prints `False`.

```text expected-result __unverified__
False
```

### 4. Check that no other SSH agent is running

> [!WHY]
>
> Another running agent changes what `sshepherd status` prints, and the test expects only the Windows service.

```powershell shell-windows
Get-Process ssh-agent, pageant -ErrorAction SilentlyContinue | Select-Object Name, Id
```

> [!WARNING]
>
> If it lists `pageant`, or more than one `ssh-agent`, stop here: close that program, then start this setup again.
>
> The test starts its own other agent later; none may be running yet.

> [!EXPECTED]
>
> A table with a `Name` and an `Id` column, and one row: `ssh-agent`, with its process ID.
>
> The process ID varies between runs.

### 5. Check that ssh has no IdentityAgent setting

> [!WHY]
>
> An `IdentityAgent` setting points `ssh` at another agent, and the test expects `ssh` to use the Windows service.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent '
```

> [!WARNING]
>
> If it prints an `identityagent` line, stop here: the test needs no `IdentityAgent` line in `~/.ssh/config`.

```text expected-result __unverified__
```

### 6. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> `SSH_AUTH_SOCK` points `ssh` at another agent, and the test expects `ssh` in this console to look for the Windows pipe.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 7. Back up ~/.ssh/config and check Pageant is not running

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
> If it stopped because `sshepherd-test-pageant.txt` or `sshepherd-test-backup` or `sshepherd-test-pageant.conf` is there, run the [Backed-Up SSH Config And Pageant Not Running Teardown](../teardown/backed-up-ssh-config-and-pageant-not-running.md), then start this setup again.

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
