# 03. Note An Agent With No Keys

## Purpose

This test checks that when the agent is running and holds no keys, but key
files exist, `sshepherd keys list` still lists the files and adds a note on
standard error that the agent lists no keys. It passes when every row is
`not in agent`, and the note matches and is on standard error.

The note's wording comes from the definition of `keys list`, which names a
locked agent as the reason one may list no keys. The Windows agent cannot be
locked at all, which [01. Lock Is Unsupported](../11-lock-and-unlock/01-lock-is-unsupported.md)
checks later in this book, so on Windows the note's second half does not
apply. PLAN.md and
PLAN_win.md give this wording as it is; whether Windows should word it
differently is question 5 in
[MANUAL_TEST_win.md](https://github.com/TonyMarkham/sshepherd/blob/main/MANUAL_TEST_win.md#problems-this-test-already-knows-about).
This test checks the wording the code prints today.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [01. List Key Files And Agent Keys](01-list-key-files-and-agent-keys.md) has passed.
- The private key file of each key the agent holds now, and its passphrase if
  it has one, so Cleanup can add it back.
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Record the keys the agent holds

Record the keys the agent holds now, in a file Cleanup reads to add them back.
This stops with an error, and records nothing, if a record from an earlier test
is still there, or if a file of the test key `sshepherd-test-n` is already
there. If it stops, run the Cleanup of the test that left the file, usually
the last test you ran whose Cleanup you did not finish, then run this again.
Do not go on if this stops.

Keep this output, and check that you have the private key file for every key
it lists. Cleanup adds back by itself only the keys whose private key file is
in your `.ssh` folder with its `.pub` file beside it. It names every other
recorded key, such as one whose private key file has no `.pub` beside it, or
is in another folder, for you to add with Windows' own `ssh-add`.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent-keys.txt"
    $key = "$HOME\.ssh\sshepherd-test-n"
    if (Test-Path $record) { throw "$record is left from an earlier test; run that test's Cleanup first" }
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l | Set-Content $record
    Get-Content $record
}
```

> [!EXPECTED]
>
> One line for each key the agent holds, each with its fingerprint, or
> `The agent has no identities.`

### S2. Make the test key

Make the test key `sshepherd-test-n`, with no passphrase, using Windows' own
`ssh-keygen`, so at least one key file exists. Note the fingerprint it prints:
steps 2 and 3 show it in place of
`Lm7Qa2Zx9VbN4cT1wKe8RhY3uJ6fD0sPgOiE5nBtWqM`.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-n"
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test n'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> The fingerprint is different for every new key.

```text expected-result __reconstructed__
256 SHA256:Lm7Qa2Zx9VbN4cT1wKe8RhY3uJ6fD0sPgOiE5nBtWqM sshepherd test n (ED25519)
```

### S3. Empty the agent

Empty the agent with Windows' own `ssh-add`.

> [!CAUTION]
>
> The next command takes every key out of the agent, your own included, so
> `ssh` and `git` can't use your keys until Cleanup adds them back. The
> Windows agent stores its keys across restarts, so they do not come back by
> themselves. Cleanup adds back the ones Setup recorded.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -D
```

```text expected-result __reconstructed__
All identities removed.
```

## Procedure

### 1. Confirm with Windows that the agent holds no keys

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result __reconstructed__
The agent has no identities.
```

### 2. List the keys

```powershell shell-windows
sshepherd keys list
```

> [!NOTE]
>
> Your fingerprint and home folder show in place of the ones below. The box
> shows only the test key's row and the `note:` line, but each of your own
> `.pub` files in `.ssh` also prints a row starting `not in agent`, sorted by
> path with the test key's row. The `note:` line comes after all the rows, with
> no code location after it, because it is a note, not an error.

```text expected-result __reconstructed__
not in agent  SHA256:Lm7Qa2Zx9VbN4cT1wKe8RhY3uJ6fD0sPgOiE5nBtWqM sshepherd test n (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-n
note: the SSH agent lists no keys; if it's locked, `sshepherd keys unlock` unlocks it
```

### 3. Check the note is on standard error

`2>$null` hides what goes to standard error, so the `note:` line does not
show.

```powershell shell-windows
sshepherd keys list 2>$null
```

> [!NOTE]
>
> Your fingerprint and home folder show in place of the ones below. The box
> shows only the test key's row, but your own rows from step 2 print too, in
> the same order as there.

```text expected-result __reconstructed__
not in agent  SHA256:Lm7Qa2Zx9VbN4cT1wKe8RhY3uJ6fD0sPgOiE5nBtWqM sshepherd test n (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-n
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Add back the keys Setup recorded

First add back the keys Setup recorded, undoing the last change Setup made.
For each `.pub` file in your `.ssh` folder whose fingerprint is in the record,
this adds the private key file beside it with Windows' `ssh-add`. A recorded
key whose private key file has no `.pub` beside it, or is not in `.ssh`, is not
added: the block names it in a warning instead, for you to add yourself with
the `ssh-add` command in C2. The record is deleted only when every
key is back. If there is no record, this changes nothing and says so.

For a key that has a passphrase, `ssh-add` asks
`Enter passphrase for <file>:`, naming that key's private key file. Type that
key's passphrase and press Enter. What you type does not show.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent-keys.txt"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so there is nothing to put back"; return }
    $keygen = "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe"
    $sshAdd = "$env:SystemRoot\System32\OpenSSH\ssh-add.exe"
    $fingerprintOf = { param($lines) foreach ($line in $lines) { if ($line -match ' (SHA256:\S+) ') { $Matches[1] } } }
    $wanted = @(& $fingerprintOf (Get-Content $record))
    foreach ($pub in Get-ChildItem "$HOME\.ssh\*.pub") {
        $fingerprint = @(& $fingerprintOf (& $keygen -lf $pub.FullName))
        $held = @(& $fingerprintOf (& $sshAdd -l))
        $private = $pub.FullName -replace '\.pub$', ''
        if ($fingerprint.Count -eq 1 -and $wanted -contains $fingerprint[0] -and $held -notcontains $fingerprint[0] -and (Test-Path $private)) {
            & $sshAdd $private
        }
    }
    $held = @(& $fingerprintOf (& $sshAdd -l))
    $missing = @($wanted | Where-Object { $held -notcontains $_ })
    if ($missing.Count -gt 0) {
        Write-Warning "add these keys yourself, then run this again: $($missing -join ', ')"
    } else {
        Remove-Item $record
        'every recorded key is back in the agent'
    }
}
```

> [!NOTE]
>
> There is one `Identity added:` line for each of your keys added back, naming
> its file and comment, so yours differ from the example below. A key with a
> passphrase also shows its `Enter passphrase for …:` prompt before its line.
> If Setup recorded `The agent has no identities.`, only the last line shows.
> If a recorded key could not be added, a `WARNING:` line naming its
> fingerprint shows in place of the last line.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\id_ed25519 (tester@DESKTOP-TEST01)
every recorded key is back in the agent
```

### C2. Add any key C1 could not add

Only if C1 ended with a `WARNING:` line naming keys, add each key it names
with this command, putting the path of that key's private key file in place of
`$HOME\.ssh\id_ed25519`. The warning names each key by its fingerprint; the
output you kept from Setup shows each fingerprint's comment, to help you find
its file. If `ssh-add` asks `Enter passphrase for <file>:`, type that key's
passphrase and press Enter. When every key it named is added, run C1 again, so
it checks them and deletes the record.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" "$HOME\.ssh\id_ed25519"
```

> [!EXPECTED]
>
> One `Identity added:` line, naming the key's private key file and its
> comment.

### C3. Remove the test key

Then take the test key out of the agent, in case a failure added it, and
delete its files. Files named `sshepherd-test-…` are only ever made by these
tests. The agent should not hold the test key, so `ssh-add` says it could not
remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. If the agent is
not running, this stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-n"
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
> This prints one line from `ssh-add`, saying it removed the test key or
> could not remove it, or nothing if the test key's files are already gone.

### C4. Start the agent if C3 found it stopped

Only if C3 stopped with "the agent is not running", start the agent, then run
C3 again:

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C5. Confirm the test key's files are gone

Then confirm the test key's files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-n", "$HOME\.ssh\sshepherd-test-n.pub"
```

```text expected-result __reconstructed__
False
False
```

### C6. Confirm the agent holds what it did before

Then confirm the agent holds what it did before. The keys added back may be in
another order than Setup recorded them.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines Setup recorded in S1.

### C7. Next

Go on to [04. List Keys With A Stopped Agent](04-list-keys-with-a-stopped-agent.md).
