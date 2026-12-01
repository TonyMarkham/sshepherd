# 04. Pageant In Use

> [!NOTE]
>
> This test is optional. It needs PuTTY 0.75 or later, and
> [03. Find Pageant](03-find-pageant.md) to have passed. If you don't have PuTTY,
> skip this test: go on to
> [05. SSH_AUTH_SOCK Points At Nothing](05-ssh-auth-sock-points-at-nothing.md).

## Purpose

This test checks that `sshepherd status`, once `ssh`'s `IdentityAgent`
setting points at PuTTY's Pageant, says `ssh` uses Pageant and warns on
standard error that `ssh` uses an agent sshepherd doesn't manage. It passes
when the output matches, and the warning is on standard error.

The definition says a conflict is shown "with its fix", but the warning it
words names no fix. This test checks the worded warning; the fix is an open
question in the definition, not a failure here.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [03. Find Pageant](03-find-pageant.md) has passed.
- PuTTY 0.75 or later, with `pageant.exe` in `C:\Program Files\PuTTY`, where
  PuTTY's installer puts it.
- Pageant not running at the start.
- An ordinary console. No elevated rights are needed.

## Setup

This test starts Pageant, writes a file `sshepherd-test-pageant.conf` in your
`.ssh` folder, and changes `~/.ssh/config`.

### S1. Back up ~/.ssh/config and check Pageant is not running

Back up `~/.ssh/config` and record its hash, or record that there is none, so
Cleanup can put it back and check it is as it was. Setup also checks that
Pageant is not running, and step 1 records the process ID of the Pageant it
starts, so Cleanup quits only that Pageant. This stops with an error, and
changes nothing, if a record or backup from an earlier run is still there, or
if Pageant is already running.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-pageant.txt"
    $config = "$HOME\.ssh\config"
    $backup = "$HOME\.ssh\config.sshepherd-test-backup"
    if ((Test-Path $record) -or (Test-Path $backup) -or (Test-Path "$HOME\.ssh\sshepherd-test-pageant.conf")) { throw "a record from an earlier run of a Pageant test is left; run its Cleanup first" }
    if (Get-Process pageant -ErrorAction SilentlyContinue) { throw "Pageant is already running; quit it from its tray icon, then run Setup again" }
    if (Test-Path $config) {
        Copy-Item $config $backup
        'backed-up', "hash $((Get-FileHash $config).Hash)" | Set-Content $record
    } else {
        'no-config' | Set-Content $record
    }
    Get-Content $record
}
```

> [!NOTE]
>
> Which of the two results you see depends on whether you have a
> `~/.ssh/config`.
>
> The second line is the file's hash: your own shows in place of the one below.

> [!WARNING]
>
> If it stopped, do what its message says, then start this Setup again.

If you have a `~/.ssh/config`, which is now copied to
`config.sshepherd-test-backup` beside it:

```text expected-result __reconstructed__
backed-up
hash 9F2B7C41D08E3A6655B1C9E07D4F2A83B6E15C90F7A2D4E8136B5C0A9F8E7D21
```

If you have no `~/.ssh/config`:

```text expected-result __reconstructed__
no-config
```

## Procedure

### 1. Start Pageant with an OpenSSH config file

Pageant writes the `IdentityAgent` line that points `ssh` at its pipe into the
file named, and keeps running in the notification area.

```powershell shell-windows
& "$env:ProgramFiles\PuTTY\pageant.exe" --openssh-config "$HOME\.ssh\sshepherd-test-pageant.conf"
```

> [!EXPECTED]
>
> Pageant's icon appears in the notification area, and the console is free
> again at once.

Then record Pageant's process ID, so Cleanup quits only this Pageant.

```powershell shell-windows
& {
    $processes = @(Get-Process pageant -ErrorAction SilentlyContinue)
    if ($processes.Count -eq 0) { throw "Pageant is not running yet; wait a moment and run this again" }
    if ($processes.Count -gt 1) { throw "$($processes.Count) Pageant processes are running, so none was recorded; go to Cleanup" }
    "pageant $($processes[0].Id)" | Add-Content "$env:TEMP\sshepherd-test-pageant.txt"
    "pageant $($processes[0].Id)"
}
```

> [!NOTE]
>
> The process ID differs on every run. Cleanup reads it from the record, so you
> need not keep it.

> [!WARNING]
>
> If this says Pageant is not running yet, wait a moment and run it again. If
> it says more than one Pageant is running, stop the test and go to Cleanup.

```text expected-result __reconstructed__
pageant 7284
```

Then show the file. Pageant may take a moment to write it: if `Get-Content`
says the file is not there, wait a moment and run this again. Do not run the
`pageant.exe` line again.

```powershell shell-windows
Get-Content "$HOME\.ssh\sshepherd-test-pageant.conf"
```

> [!EXPECTED]
>
> The file holds one line starting `IdentityAgent` and naming a pipe that
> starts `\\.\pipe\pageant.`.

### 2. Confirm Pageant's pipe with Windows

```powershell shell-windows
(Get-ChildItem \\.\pipe\ | Where-Object Name -like 'pageant*').Name
```

> [!NOTE]
>
> Your user name shows in place of `tester`, and your own hash in place of the
> one below. The name below is the pipe named in the file from step 1, without
> the `\\.\pipe\` in front.

```text expected-result __reconstructed__
pageant.tester.0f6c3d9e2b7a41858c5e9d0b3a7f2e1c64d8b0a9f3e2c1d7b6a5948372615e0d
```

### 3. Point ssh at Pageant

Put an `Include` of Pageant's file at the very top of `~/.ssh/config`, so its
`IdentityAgent` line applies to every host.

> [!CAUTION]
>
> This changes `~/.ssh/config`, so every `ssh` and `git` connection uses
> Pageant's keys instead of the Windows agent's until Cleanup puts the file
> back as Setup recorded it.

```powershell shell-windows
& {
    $config = "$HOME\.ssh\config"
    $old = if (Test-Path $config) { Get-Content $config -Raw } else { '' }
    "Include sshepherd-test-pageant.conf`n$old" | Set-Content $config -NoNewline
    Get-Content $config -TotalCount 1
}
```

```text expected-result __reconstructed__
Include sshepherd-test-pageant.conf
```

### 4. Confirm ssh now looks at Pageant's pipe

Use Windows' own `ssh`, which is the one sshepherd asks. If the pipe's name it
prints differs from step 2, for example with single backslashes, note it,
because `status` compares the two.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent'
```

> [!EXPECTED]
>
> One line, `identityagent` followed by the pipe from step 2, written
> `\\.\pipe\pageant.` and the rest of its name.
>
> This result is unverified: how `ssh` reads the backslashes in Pageant's line
> is not settled by sshepherd's code or documentation.

### 5. Run status

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> Your user name shows in place of `tester`, and your own hash in place of the
> one below.
>
> The `ssh uses:` and `warning:` lines depend on step 4, whose result is
> unverified. They print only if `ssh` names Pageant's pipe as step 2 listed
> it.

> [!WARNING]
>
> If step 4 printed the pipe's name differently, for example with single
> backslashes, neither line prints: note that in your report.

```text expected-result __reconstructed__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Pageant at \\.\pipe\pageant.tester.0f6c3d9e2b7a41858c5e9d0b3a7f2e1c64d8b0a9f3e2c1d7b6a5948372615e0d
ssh uses: Pageant at \\.\pipe\pageant.tester.0f6c3d9e2b7a41858c5e9d0b3a7f2e1c64d8b0a9f3e2c1d7b6a5948372615e0d
warning: ssh uses Pageant, not the agent sshepherd manages
```

### 6. Check the warning is on standard error

`2>$null` hides what goes to standard error, so a `warning:` line on standard
error does not show.

```powershell shell-windows
sshepherd status 2>$null
```

> [!NOTE]
>
> Your user name and hash show in place of the ones below, as in step 5. If
> step 5 printed no `ssh uses:` line, this prints none either. The `warning:`
> line is gone.

```text expected-result __reconstructed__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Pageant at \\.\pipe\pageant.tester.0f6c3d9e2b7a41858c5e9d0b3a7f2e1c64d8b0a9f3e2c1d7b6a5948372615e0d
ssh uses: Pageant at \\.\pipe\pageant.tester.0f6c3d9e2b7a41858c5e9d0b3a7f2e1c64d8b0a9f3e2c1d7b6a5948372615e0d
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Quit Pageant and put ~/.ssh/config back

Quit the Pageant step 1 started, delete its config file, put `~/.ssh/config`
back as Setup recorded it, and check it against the hash Setup recorded. This
quits Pageant only by the process ID step 1 recorded, and only if a process
with that ID is still Pageant, so it never quits a Pageant of your own. If no
ID was recorded, because the test stopped before then, it quits no Pageant. If
there is no record at all, this changes nothing and says so.

```powershell shell-windows
& {
    $ErrorActionPreference = 'Stop'
    $record = "$env:TEMP\sshepherd-test-pageant.txt"
    $config = "$HOME\.ssh\config"
    $backup = "$HOME\.ssh\config.sshepherd-test-backup"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so there is nothing to put back"; return }
    $lines = @(Get-Content $record)
    $pageantLine = $lines | Where-Object { $_ -match '^pageant \d+$' } | Select-Object -Last 1
    if ($pageantLine) {
        $pageantId = [int]($pageantLine -replace '^pageant ', '')
        $process = Get-Process -Id $pageantId -ErrorAction SilentlyContinue
        if ($process -and $process.ProcessName -eq 'pageant') { Stop-Process -Id $pageantId }
    }
    Remove-Item "$HOME\.ssh\sshepherd-test-pageant.conf" -ErrorAction SilentlyContinue
    if ($lines[0] -eq 'backed-up') {
        Move-Item $backup $config -Force
        $hashLine = $lines | Where-Object { $_ -like 'hash *' } | Select-Object -First 1
        if ($hashLine -eq "hash $((Get-FileHash $config).Hash)") { 'config is as it was' } else { Write-Warning "$config is not as Setup found it; note this in your report" }
    } elseif (Test-Path $config) {
        Remove-Item $config
    }
    Remove-Item $record
}
```

```text expected-result __reconstructed__
config is as it was
```

This is what it prints if Setup printed `backed-up`: `~/.ssh/config` is back,
with the same hash as Setup recorded. If it prints a warning that the file is
not as Setup found it instead, the test fails. If Setup printed `no-config`,
it prints nothing. If there is no record, it prints only a warning that the
record is missing, and changes nothing.

### C2. Confirm Pageant is not running and ssh no longer points at it

Then confirm Pageant is not running and `ssh` no longer points at it.

```powershell shell-windows
Get-Process pageant -ErrorAction SilentlyContinue
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent'
```

> [!WARNING]
>
> If this lists a Pageant, Cleanup had no process ID for it in the record, so
> it left it running: quit it from its tray icon, then run C2 again.

> [!EXPECTED]
>
> Nothing is printed: Pageant is not running, and `ssh` has no
> `IdentityAgent` setting.

### C3. Confirm Pageant's config file and the backup are gone

Then confirm Pageant's config file and the backup are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-pageant.conf", "$HOME\.ssh\config.sshepherd-test-backup"
```

```text expected-result __reconstructed__
False
False
```

### C4. Confirm ~/.ssh/config is there only if it was before

Then confirm `~/.ssh/config` is there only if it was before the test.

```powershell shell-windows
Test-Path "$HOME\.ssh\config"
```

> [!NOTE]
>
> Which of the two results you see depends on what Setup printed.

If Setup printed `backed-up`:

```text expected-result __reconstructed__
True
```

If Setup printed `no-config`:

```text expected-result __reconstructed__
False
```

### C5. Next

Go on to [05. SSH_AUTH_SOCK Points At Nothing](05-ssh-auth-sock-points-at-nothing.md).
