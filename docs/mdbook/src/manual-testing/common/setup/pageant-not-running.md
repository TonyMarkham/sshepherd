# Pageant Not Running Setup

> [!PURPOSE]
>
> Checks the console, that no other SSH agent is running, and that `ssh` in this console uses the Windows agent, then records that Pageant is not running, so the teardown quits only the Pageant the test starts.

### 1. Check you have PuTTY 0.75 or later

> [!WHY]
>
> This test is optional, and needs PuTTY 0.75 or later: earlier versions serve no pipe.

> [!WARNING]
>
> If you don't have it, skip [03. Find Pageant](../../14-other-agents/03-find-pageant.md) and [04. Pageant In Use](../../14-other-agents/04-pageant-in-use.md), which needs PuTTY and this test: go on to [05. SSH_AUTH_SOCK Points At Nothing](../../14-other-agents/05-ssh-auth-sock-points-at-nothing.md).

> [!EXPECTED]
>
> You have PuTTY 0.75 or later, with `pageant.exe` in `C:\Program Files\PuTTY`, where PuTTY's installer puts it.

### 2. Check that 01. Report A Running Agent has passed

> [!WHY]
>
> That test shows what `status` prints with no other agent, which this test's results build on.

> [!WARNING]
>
> If it did not pass, skip this test and note in your report why: nothing has been changed yet, so there is nothing to tear down.

> [!EXPECTED]
>
> Your report records [01. Report A Running Agent](../../01-status/01-report-a-running-agent.md) as passed.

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

### 7. Record that Pageant is not running

> [!WHY]
>
> The teardown quits Pageant only when this record says the test started it.

> [!NOTE]
>
> This stops with an error, and records nothing, if a record from an earlier run is still there or Pageant is already running.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-find-pageant.txt"
    if (Test-Path $record) { throw "$record is left from an earlier run of this test; run its teardown first" }
    if (Get-Process pageant -ErrorAction SilentlyContinue) { throw "Pageant is already running; quit it from its tray icon, then run the setup again" }
    'not-running' | Set-Content $record
    Get-Content $record
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-find-pageant.txt` is there, run the [Pageant Not Running Teardown](../teardown/pageant-not-running.md), then start this setup again.

```text expected-result __unverified__
not-running
```
