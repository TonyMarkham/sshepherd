# 08. Remove Every Key

## Purpose

This test checks that `sshepherd keys remove --all` takes every key out of the
agent and says so, with the note that on Windows the keys won't come back when
the agent restarts. It passes when the message matches, and Windows'
`ssh-add -l` says the agent has no identities.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- The passphrase of each of your own keys that the agent holds, because
  Cleanup adds them back with `ssh-add`, which asks for it.
- An ordinary console. No elevated rights are needed.

## Setup

This test removes your own keys from the agent as well as the test key.
Setup records the keys the agent holds, and the private key file in your
`.ssh` folder that each of your keys comes from, so Cleanup can add them back.

### S1. Take SSH_AUTH_SOCK out, then check what is left and what Cleanup can add back

First take `SSH_AUTH_SOCK` out of this console if it is set, because `ssh-add`
would otherwise list another agent's keys, not the Windows agent's. A new
console gets it back if it is set for your account, so run the rest of this
test in this console. Then check that nothing is left from an earlier test,
and see which of the agent's keys Cleanup can add back. This stops with an
error if a record of the agent's keys from an earlier test is still there, or a
test key file named `sshepherd-test-ra`. Apart from `SSH_AUTH_SOCK`, it changes
nothing.

```powershell shell-windows
& {
    if ($env:SSH_AUTH_SOCK) { Remove-Item Env:SSH_AUTH_SOCK }
    if ($env:SSH_AUTH_SOCK) { throw "SSH_AUTH_SOCK is still set to $env:SSH_AUTH_SOCK" }
    $held = "$env:TEMP\sshepherd-test-agent-keys.txt"
    $files = "$env:TEMP\sshepherd-test-agent-key-files.txt"
    $key = "$HOME\.ssh\sshepherd-test-ra"
    if ((Test-Path $held) -or (Test-Path $files)) { throw "a record of the agent's keys is left from an earlier test; run that test's Cleanup first" }
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    $list = @(& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l)
    $pubs = @(Get-ChildItem "$HOME\.ssh" -Filter *.pub | Where-Object Name -notlike 'sshepherd-test-*' | ForEach-Object {
        [pscustomobject]@{ Fingerprint = ((& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf $_.FullName 2>$null) -split ' ')[1]; Private = $_.FullName -replace '\.pub$', '' }
    })
    $list | Where-Object { $_ -eq 'The agent has no identities.' }
    $list | Where-Object { ($_ -split ' ')[1] -like 'SHA256:*' } | ForEach-Object {
        $line = $_
        $fingerprint = ($line -split ' ')[1]
        $private = $pubs | Where-Object { $_.Fingerprint -eq $fingerprint -and (Test-Path $_.Private) } | Select-Object -First 1 -ExpandProperty Private
        if ($private) { "$fingerprint $private" } else { "$line (no file)" }
    }
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-ra` is there, an earlier run of this
> test was not cleaned up, because only this test makes that key: run this
> page's Cleanup, then start this Setup again.
>
> If it stopped because a record is there, run the Cleanup of the test that
> left it, usually the last one whose Cleanup you did not finish, then start
> this Setup again. If only `sshepherd-test-agent-keys.txt` is there, with no
> `sshepherd-test-agent-key-files.txt` beside it,
> [03. Note An Agent With No Keys](../06-list-keys/03-note-an-agent-with-no-keys.md)
> left it; otherwise this test or
> [09. Remove Every Key From An Empty Agent](09-remove-every-key-from-an-empty-agent.md)
> did.
>
> If any line it printed ends `(no file)`, that line is the key as `ssh-add -l`
> lists it, comment included. If its comment starts `sshepherd test`, the key
> is left in the agent by an earlier test: run that test's Cleanup, then start
> this Setup again. Otherwise stop this test here, since nothing has been
> changed: Cleanup could not add that key back.

> [!EXPECTED]
>
> One line for each key the agent holds: its `SHA256:` fingerprint, then the
> private key file in your `.ssh` folder whose `.pub` file has that
> fingerprint. When there is no such private key file, the line is instead the
> one `ssh-add -l` lists for that key, with its size, fingerprint, comment and
> type, followed by `(no file)`. When the agent holds no keys, the only line is
> `The agent has no identities.`

### S2. Record the agent's keys

Then record the agent's keys in two files in your temporary folder, which
Cleanup reads: `sshepherd-test-agent-keys.txt` holds the lines `ssh-add -l`
prints, and `sshepherd-test-agent-key-files.txt` holds one line for each key,
its fingerprint then its private key file, so Cleanup can add each key back
from its own file. When the agent holds no keys, the records are still
written, and Cleanup then adds nothing back.

This stops with an error, recording and changing nothing, if `SSH_AUTH_SOCK`
is set, if a record of the agent's keys is already there, if `ssh-add -l`
printed nothing, or if any of the agent's keys has no private key file.

```powershell shell-windows
& {
    if ($env:SSH_AUTH_SOCK) { throw "SSH_AUTH_SOCK is set to $env:SSH_AUTH_SOCK; this test needs it unset" }
    $held = "$env:TEMP\sshepherd-test-agent-keys.txt"
    $files = "$env:TEMP\sshepherd-test-agent-key-files.txt"
    if ((Test-Path $held) -or (Test-Path $files)) { throw "a record of the agent's keys is already there, so nothing was recorded; run the Cleanup of the test that left it first" }
    $list = @(& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l)
    if ($list.Count -eq 0) { throw "ssh-add -l printed nothing, so nothing was recorded" }
    $pubs = @(Get-ChildItem "$HOME\.ssh" -Filter *.pub | Where-Object Name -notlike 'sshepherd-test-*' | ForEach-Object {
        [pscustomobject]@{ Fingerprint = ((& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf $_.FullName 2>$null) -split ' ')[1]; Private = $_.FullName -replace '\.pub$', '' }
    })
    $keys = @($list | Where-Object { ($_ -split ' ')[1] -like 'SHA256:*' } | ForEach-Object {
        $line = $_
        $fingerprint = ($line -split ' ')[1]
        $private = $pubs | Where-Object { $_.Fingerprint -eq $fingerprint -and (Test-Path $_.Private) } | Select-Object -First 1 -ExpandProperty Private
        [pscustomobject]@{ Line = $line; Fingerprint = $fingerprint; Private = $private }
    })
    $missing = @($keys | Where-Object { -not $_.Private })
    if ($missing.Count -gt 0) { throw "no private key file was found for $($missing.Line -join '; '), so nothing was recorded" }
    [System.IO.File]::WriteAllLines($held, [string[]]$list)
    [System.IO.File]::WriteAllLines($files, [string[]]@($keys | ForEach-Object { "$($_.Fingerprint) $($_.Private)" }))
    $list | Where-Object { $_ -eq 'The agent has no identities.' }
    $keys | ForEach-Object { "$($_.Fingerprint) $($_.Private)" }
}
```

> [!WARNING]
>
> If it stopped because `SSH_AUTH_SOCK` is set, start this Setup again from the
> check above. If it stopped because a record is already there, run the Cleanup
> of the test that left it, which is this one if you ran this block before,
> then start this Setup again. If it stopped because `ssh-add -l` printed
> nothing, or because no private key file was found for one of the agent's
> keys, stop this test here: nothing has been changed, so there is nothing to
> clean up.

> [!EXPECTED]
>
> One line for each key recorded: its `SHA256:` fingerprint, then its private
> key file, the same lines the check above printed. When the agent holds no
> keys, the only line is `The agent has no identities.`

### S3. Make the test key and add it to the agent

Make the test key `sshepherd-test-ra`, with no passphrase, using Windows' own
`ssh-keygen`, and add it to the agent with Windows' own `ssh-add`, so the
agent holds at least one key.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-ra"
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test ra'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-ra (sshepherd test ra)
```

## Procedure

### 1. Remove every key

> [!CAUTION]
>
> This takes your own keys out of the agent too, so `ssh` and `git` cannot use
> them until Cleanup adds them back. On Windows the removal is permanent: the
> keys do not come back when the agent restarts.

```powershell shell-windows
sshepherd keys remove --all
```

```text expected-result __reconstructed__
removed every key from the SSH agent; it won't come back when the agent restarts
```

### 2. Confirm with Windows that the agent is empty

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result __reconstructed__
The agent has no identities.
```

### 3. Confirm the key files are untouched

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-ra", "$HOME\.ssh\sshepherd-test-ra.pub"
```

```text expected-result __reconstructed__
True
True
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Take SSH_AUTH_SOCK out of this console

Before anything else, take `SSH_AUTH_SOCK` out of this console if it is set,
because the blocks below that run `ssh-add` would otherwise talk to another
agent: keys would go back to the wrong agent, and the checks would compare
the wrong agent's keys. Run the rest of Cleanup in this console.

```powershell shell-windows
& {
    if ($env:SSH_AUTH_SOCK) { Remove-Item Env:SSH_AUTH_SOCK }
    if ($env:SSH_AUTH_SOCK) { throw "SSH_AUTH_SOCK is still set to $env:SSH_AUTH_SOCK" }
    'SSH_AUTH_SOCK is not set'
}
```

```text expected-result __reconstructed__
SSH_AUTH_SOCK is not set
```

### C2. Remove the test key and delete its files

Take the test key out of the agent, in case the test failed before removing
it, then delete its files. Files named `sshepherd-test-…` are only ever made by
these tests. If the agent does not hold the key, `ssh-add` says it could not
remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-ra"
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    if (Test-Path "$key.pub") {
        if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the test key can't be removed from it; run ``sshepherd start``, then this block again" }
        & "$openssh\ssh-add.exe" -d "$key.pub"
        $fingerprint = (& "$openssh\ssh-keygen.exe" -lf "$key.pub").Split(' ')[1]
        if ((& "$openssh\ssh-add.exe" -l) -match [regex]::Escape($fingerprint)) { throw "the agent still holds $fingerprint, so the key files were kept" }
    }
    Remove-Item $key, "$key.pub" -ErrorAction SilentlyContinue
}
```

> [!EXPECTED]
>
> `ssh-add` prints a line starting `Identity removed:` with the test key's
> file, or, if the agent did not hold the key, a line starting
> `Could not remove identity`. If the test key's files are already gone,
> nothing is printed.

### C3. Start the agent if it is not running

Only if C2 stopped because the agent is not running: start the agent, then
run C2 again.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C4. Add back your keys

Then add back each of your keys from the private key file Setup recorded for
it. Type each key's passphrase when `ssh-add` asks for it. If there is no
record of the files, no keys are added and this says so.

```powershell shell-windows
& {
    $files = "$env:TEMP\sshepherd-test-agent-key-files.txt"
    if (-not (Test-Path $files)) { Write-Warning "$files is missing, so no keys are added back"; return }
    Get-Content $files | ForEach-Object { & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" ($_ -split ' ', 2)[1] }
}
```

> [!EXPECTED]
>
> For each file Setup recorded, a passphrase prompt naming the file if the key
> has a passphrase, then a line starting `Identity added:` with the file and
> the key's comment. Nothing
> is printed when Setup recorded no files. If there is no record of the files,
> a `WARNING:` line says no keys are added back.

### C5. Compare the agent's keys with the ones Setup recorded

Then compare the fingerprints of the keys the agent holds with the ones Setup
recorded. The line `The agent has no identities.` has no fingerprint, so it is
left out on both sides. If there is no record of the keys, this compares
nothing and says so.

```powershell shell-windows
& {
    $held = "$env:TEMP\sshepherd-test-agent-keys.txt"
    if (-not (Test-Path $held)) { Write-Warning "$held is missing, so there is nothing to compare"; return }
    $recorded = @(Get-Content $held | ForEach-Object { ($_ -split ' ')[1] } | Where-Object { $_ -like 'SHA256:*' })
    $now = @(& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l | ForEach-Object { ($_ -split ' ')[1] } | Where-Object { $_ -like 'SHA256:*' })
    if ($recorded.Count -eq 0 -or $now.Count -eq 0) {
        $recorded | ForEach-Object { [pscustomobject]@{ InputObject = $_; SideIndicator = '<=' } }
        $now | ForEach-Object { [pscustomobject]@{ InputObject = $_; SideIndicator = '=>' } }
    } else {
        Compare-Object $recorded $now
    }
}
```

> [!WARNING]
>
> A line marked `=>` is a key the agent holds that Setup did not record, which
> this test did not add: note it in your report. It does not stop Cleanup.
>
> A line marked `<=` is a fingerprint Setup recorded that the agent no longer
> holds.

> [!EXPECTED]
>
> Nothing is printed: the agent holds every key Setup recorded, and no other.

### C6. Add back any key the agent no longer holds

Only if the comparison printed a `<=` line: add back, with Windows' own
`ssh-add`, each key Setup recorded that the agent no longer holds, from the
private key file Setup recorded for its fingerprint. Type each key's
passphrase when asked, then run C5 again. If there is no record of the keys or
of their files, no keys are added and this says so. If it warns that no
private key file is recorded for a fingerprint, Cleanup cannot add that key
back: note the fingerprint in your report.

```powershell shell-windows
& {
    $held = "$env:TEMP\sshepherd-test-agent-keys.txt"
    $files = "$env:TEMP\sshepherd-test-agent-key-files.txt"
    if (-not ((Test-Path $held) -and (Test-Path $files))) { Write-Warning "a record of the agent's keys or of their files is missing, so no keys are added back"; return }
    $recorded = @(Get-Content $files | ForEach-Object { $parts = $_ -split ' ', 2; [pscustomobject]@{ Fingerprint = $parts[0]; Private = $parts[1] } })
    $now = @(& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l | ForEach-Object { ($_ -split ' ')[1] } | Where-Object { $_ -like 'SHA256:*' })
    Get-Content $held | ForEach-Object { ($_ -split ' ')[1] } | Where-Object { $_ -like 'SHA256:*' -and $now -notcontains $_ } | ForEach-Object {
        $fingerprint = $_
        $private = $recorded | Where-Object Fingerprint -eq $fingerprint | Select-Object -First 1 -ExpandProperty Private
        if ($private) { & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $private } else { Write-Warning "no private key file is recorded for $fingerprint, so it is not added back" }
    }
}
```

> [!EXPECTED]
>
> For each key Setup recorded that the agent no longer holds, a passphrase
> prompt naming its recorded file if the key has a passphrase, then a line
> starting `Identity added:` with the file and the key's comment. A `WARNING:`
> line names any fingerprint with no recorded file, or says a record is
> missing.

### C7. Delete both records

Once the comparison prints no `<=` line, other than any you noted in your
report as having no recorded file, delete both records. Until then, keep
them: running this Cleanup again adds back the keys from the same list.

```powershell shell-windows
Remove-Item "$env:TEMP\sshepherd-test-agent-keys.txt", "$env:TEMP\sshepherd-test-agent-key-files.txt" -ErrorAction SilentlyContinue
```

> [!EXPECTED]
>
> Nothing is printed.

### C8. Confirm both records are gone

Then confirm both records are gone.

```powershell shell-windows
Test-Path "$env:TEMP\sshepherd-test-agent-keys.txt", "$env:TEMP\sshepherd-test-agent-key-files.txt"
```

```text expected-result __reconstructed__
False
False
```

### C9. Confirm the test key's files are gone

Then confirm the test key's files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-ra", "$HOME\.ssh\sshepherd-test-ra.pub"
```

```text expected-result __reconstructed__
False
False
```

### C10. Next

Go on to [09. Remove Every Key From An Empty Agent](09-remove-every-key-from-an-empty-agent.md).
