# 09. Add The Standard Key Files

## Purpose

This test checks that `sshepherd keys add`, with no key named, adds the
standard key files in your `.ssh` folder that exist, `id_ed25519`, `id_ecdsa`
and `id_rsa`, in that order, and skips any the agent already holds without
asking for its passphrase. It passes when each standard key file gets its
result in that order, running it again reports every one as already held with
no passphrase prompt, and Windows' `ssh-add -l` shows the agent holding every
one of them.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [01. Add By Private Key File](01-add-by-private-key-file.md) and
  [02. Add A Key Already Held](02-add-a-key-already-held.md) have passed.
- At least one of your own standard key files, `id_ed25519`, `id_ecdsa` or
  `id_rsa`, in your `.ssh` folder, and each one you have with its `.pub` beside
  it. Without a `.pub`, sshepherd cannot tell whether the agent already holds
  the key, so this test's results do not apply. If you have no standard key
  files, skip this test:
  [10. Refuse When There Are No Standard Key Files](10-refuse-when-there-are-no-standard-key-files.md)
  covers that case.
- An ordinary console with a keyboard: `ssh-add` asks for the passphrase of
  any standard key that has one and is not in the agent yet. No elevated rights
  are needed.
- The passphrases of your own standard keys, if they have them.

## Setup

This test uses your own standard key files, and never changes or deletes them.

### S1. List the standard key files you have

First list the standard key files you have, with their `.pub` files. This
changes nothing. It lists only names from `id_ed25519`, `id_ed25519.pub`,
`id_ecdsa`, `id_ecdsa.pub`, `id_rsa` and `id_rsa.pub`; other files, such as
`id_rsa_github`, are not listed. Keep this output: steps 1 and 2 give one
result for each private key file it lists, in the order `id_ed25519`,
`id_ecdsa`, `id_rsa`.

```powershell shell-windows
Get-ChildItem "$HOME\.ssh\*" -Include id_ed25519, id_ed25519.pub, id_ecdsa, id_ecdsa.pub, id_rsa, id_rsa.pub | Select-Object Name
```

> [!NOTE]
>
> The output below is for someone whose only standard key is `id_ed25519`.

> [!WARNING]
>
> If it listed no private key file, or a private key file without its `.pub`,
> stop here and skip this test: go on to
> [10. Refuse When There Are No Standard Key Files](10-refuse-when-there-are-no-standard-key-files.md).

```text expected-result __reconstructed__
Name
----
id_ed25519
id_ed25519.pub
```

### S2. Record the keys the agent holds

The test can add your standard keys to the agent, so record which keys the
agent holds now, in a file Cleanup reads. This stops with an error, and records
nothing, if a record from an earlier run is still there. Keep this output.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-standard-keys.txt"
    if (Test-Path $record) { throw "$record is left from an earlier run; run this test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l | Set-Content $record
    Get-Content $record
}
```

> [!WARNING]
>
> If it stopped, do not go on: run this test's Cleanup, then start this Setup
> again.

> [!EXPECTED]
>
> This prints one line for each key the agent holds, or
> `The agent has no identities.`

## Procedure

### 1. Add with no key named

For each standard key that has a passphrase and is not in the agent yet,
`ssh-add` asks for its passphrase: type it and press Enter. What you type is
not shown. A key with no passphrase, or one the agent already holds, asks for
nothing.

Note the fingerprint on each `added` line: step 3 and Cleanup look for them.

```powershell shell-windows
sshepherd keys add
```

> [!NOTE]
>
> Your home folder, your key's comment and its fingerprint show in place of
> the ones below.
>
> You get one result like the ones below for each standard key file Setup
> listed, in the order `id_ed25519`, `id_ecdsa`, `id_rsa`. A key with no
> passphrase has no `Enter passphrase` line.

For an `id_ed25519` with a passphrase, which the agent did not hold:

```text expected-result __reconstructed__
Enter passphrase for C:\Users\tester\.ssh\id_ed25519:
Identity added: C:\Users\tester\.ssh\id_ed25519 (tester@TESTPC)
added SHA256:Jq4mVx8nTb2wKc7rLe1sYh5uDg9pFo3iZa6tNk0vWyE tester@TESTPC (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it
```

For a standard key the agent already holds, there is one line instead, as
below and in step 2.

```text expected-result __reconstructed__
the SSH agent already holds SHA256:Jq4mVx8nTb2wKc7rLe1sYh5uDg9pFo3iZa6tNk0vWyE tester@TESTPC (ssh-ed25519)
```

### 2. Add with no key named again

```powershell shell-windows
sshepherd keys add
```

> [!NOTE]
>
> The output below is for someone whose only standard key is `id_ed25519`.
>
> Every standard key is in the agent now, so each one is skipped. No passphrase
> is asked for, and there is no `Identity added:` line. You get one such line
> for each standard key file Setup listed, in the order `id_ed25519`,
> `id_ecdsa`, `id_rsa`, with your keys' fingerprints and comments.

```text expected-result __reconstructed__
the SSH agent already holds SHA256:Jq4mVx8nTb2wKc7rLe1sYh5uDg9pFo3iZa6tNk0vWyE tester@TESTPC (ssh-ed25519)
```

### 3. Confirm with Windows that the agent holds every standard key

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints every key line Setup recorded, plus one line for each `added`
> line in step 1, with the same fingerprint. If Setup recorded
> `The agent has no identities.`, the new lines are the only output. Every
> fingerprint step 2 showed is in this list.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

Take out of the agent only the standard keys it did not hold when Setup ran,
then delete the record. Your key files are not touched.

### C1. List the standard keys Cleanup would take out

> [!CAUTION]
>
> Cleanup goes by the record Setup made. If that record is from an earlier run
> whose Cleanup you did not finish, a standard key you have added to the agent
> yourself since then is not in it, and Cleanup would take that key out of the
> agent too. Your key files are never touched, but you would have to add the
> key again. So first list what Cleanup would take out, then choose.

First list the standard keys the agent holds now that it did not hold when
Setup ran. This list block changes nothing. The agent must be running for the
list to be complete, so if the agent is not running, the list block stops with
a message and lists nothing.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-standard-keys.txt"
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so there is nothing to put back"; return }
    if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so what it holds can't be listed; run ``sshepherd start``, then this list again" }
    $before = Get-Content $record
    $now = & "$openssh\ssh-add.exe" -l
    foreach ($name in 'id_ed25519', 'id_ecdsa', 'id_rsa') {
        $public = "$HOME\.ssh\$name.pub"
        if (-not (Test-Path $public)) { continue }
        $fingerprint = (& "$openssh\ssh-keygen.exe" -lf $public).Split(' ')[1]
        if (($now -match [regex]::Escape($fingerprint)) -and -not ($before -match [regex]::Escape($fingerprint))) { "$name $fingerprint" }
    }
}
```

> [!WARNING]
>
> If it printed only the warning that the record is missing, there is nothing
> to take out: skip to the checks at the end of Cleanup, C5 and C6.

> [!EXPECTED]
>
> This prints one line for each such key, its file name and its fingerprint,
> or nothing when there is none. If there is no record, it prints only a
> warning that the record is missing.

### C2. Start the agent if C1 stopped

Only if the list block in C1 stopped because the agent is not running, run
this start block to start the agent, then run C1 again before you choose.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C3. Take the listed keys out of the agent and delete the record

Then take the listed keys out of the agent and delete the record. Run this
removal block only if every fingerprint the list block in C1 listed is one you
noted on an `added` line in step 1, or it listed nothing. If it listed a key
that step 1 did not add, skip this step and run the record-only block in C4
instead.

The Windows agent keeps its keys while it is stopped, so the removal block
deletes the record only once the agent is running and no longer holds any
standard key Setup did not record. Otherwise it stops with a message and keeps
the record.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-standard-keys.txt"
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so there is nothing to put back"; return }
    if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the standard keys can't be removed from it; run ``sshepherd start``, then this Cleanup again from its list" }
    $before = Get-Content $record
    foreach ($name in 'id_ed25519', 'id_ecdsa', 'id_rsa') {
        $public = "$HOME\.ssh\$name.pub"
        if (-not (Test-Path $public)) { continue }
        $fingerprint = (& "$openssh\ssh-keygen.exe" -lf $public).Split(' ')[1]
        if ($before -match [regex]::Escape($fingerprint)) { continue }
        & "$openssh\ssh-add.exe" -d $public
        if ((& "$openssh\ssh-add.exe" -l) -match [regex]::Escape($fingerprint)) { throw "the agent still holds $fingerprint, so the record was kept" }
    }
    Remove-Item $record
}
```

> [!WARNING]
>
> If the removal block stopped because the agent is not running, the agent
> stopped after the list block ran: run C2, then run this Cleanup again from
> C1, and choose again.

> [!EXPECTED]
>
> This prints one line from `ssh-add` for each of your standard keys that Setup
> did not record: that it removed the key, for each key the list block listed,
> or that it could not remove it, for a key the agent does not hold.

### C4. Delete only the record, if C1 listed a key step 1 did not add

Only if the list block in C1 showed a key that step 1 did not add, run this
record-only block instead of the removal block in C3. It deletes the record
and changes nothing in the agent.

```powershell shell-windows
Remove-Item "$env:TEMP\sshepherd-test-standard-keys.txt"
```

> [!EXPECTED]
>
> This prints nothing.

### C5. Confirm the agent holds what it did before

Then confirm the agent holds what it did before.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!WARNING]
>
> If the agent lists a key Setup did not record that is not one you chose to
> keep, something other than this test added it while the test ran: note which
> key it is in your report.

> [!EXPECTED]
>
> This prints the same lines Setup recorded, plus any key you chose to keep in
> the agent.

### C6. Confirm the record is gone

Then confirm the record is gone.

```powershell shell-windows
Test-Path "$env:TEMP\sshepherd-test-standard-keys.txt"
```

```text expected-result __reconstructed__
False
```

### C7. Next

Go on to [10. Refuse When There Are No Standard Key Files](10-refuse-when-there-are-no-standard-key-files.md).
