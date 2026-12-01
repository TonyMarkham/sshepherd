# 02. Skip A Damaged Key File

## Purpose

This test checks that a `.pub` file in your `.ssh` folder that is not an
OpenSSH public key is reported on standard error after the table, and does not
stop `sshepherd keys list` from showing the other keys. It passes when the
table still shows the good test key, and the skipped line matches and is on
standard error.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Make a good test key and a damaged key file

Make a good test key, `sshepherd-test-k`, with no passphrase, using Windows'
own `ssh-keygen`, and a damaged public key file, `sshepherd-test-bad.pub`,
which holds the words `not a key`. This stops with an error, and makes nothing,
if a file of any of those names is already there. If it stops, run the Cleanup
of the test that left the file, usually the last test you ran whose Cleanup
you did not finish, then run this again.

Note the fingerprint it prints: the steps below show it in place of
`Pj5Nw0Xr7Kd2Zc9Mt4Ls1Qb6Vh3Fy8Ga5Ue0Ti7Oc2R`.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-k"
    $bad = "$HOME\.ssh\sshepherd-test-bad.pub"
    foreach ($file in $key, "$key.pub", $bad, "$HOME\.ssh\sshepherd-test-bad") {
        if (Test-Path $file) { throw "$file is left from an earlier test; run that test's Cleanup first" }
    }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test k'
    Set-Content $bad 'not a key'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> The fingerprint is different for every new key.

```text expected-result __reconstructed__
256 SHA256:Pj5Nw0Xr7Kd2Zc9Mt4Ls1Qb6Vh3Fy8Ga5Ue0Ti7Oc2R sshepherd test k (ED25519)
```

## Procedure

### 1. List the keys

```powershell shell-windows
sshepherd keys list
```

> [!NOTE]
>
> Your fingerprint and home folder show in place of the ones below. The box
> shows only the test key's row and the `skipped` line, but your own keys' rows
> print too: a row for each of your own `.pub` files in `.ssh`, sorted by path
> with the test key's row, then a row for each key the agent holds that no file
> there matches. The `skipped` line comes after all the rows. If the agent holds
> no keys, a `note:` line follows it, which
> [03. Note An Agent With No Keys](03-note-an-agent-with-no-keys.md) covers.
>
> The `skipped` line ends with one code location in square brackets, which the
> box leaves out because its file, line and column change with the code.
>
> There is no row for `sshepherd-test-bad.pub`.

```text expected-result __reconstructed__
not in agent  SHA256:Pj5Nw0Xr7Kd2Zc9Mt4Ls1Qb6Vh3Fy8Ga5Ue0Ti7Oc2R sshepherd test k (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-k
skipped C:\Users\tester\.ssh\sshepherd-test-bad.pub: it is not an OpenSSH public key file
```

### 2. Check the skipped line is on standard error

`2>$null` hides what goes to standard error, so the `skipped` line does not
show.

```powershell shell-windows
sshepherd keys list 2>$null
```

> [!NOTE]
>
> Your fingerprint and home folder show in place of the ones below. The box
> shows only the test key's row, but your own rows from step 1 print too, in
> the same order as there.

```text expected-result __reconstructed__
not in agent  SHA256:Pj5Nw0Xr7Kd2Zc9Mt4Ls1Qb6Vh3Fy8Ga5Ue0Ti7Oc2R sshepherd test k (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-k
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the test key and the damaged file

Delete the damaged file, which is not a key. Then take the good test key out of
the agent, in case a failure added it, and delete its files. Files named
`sshepherd-test-…` are only ever made by these tests. The agent should not hold
the good key, so `ssh-add` says it could not remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the good key's files
are deleted only once the agent is running and no longer holds the key. If the
agent is not running, this stops with a message and keeps them.

```powershell shell-windows
& {
    Remove-Item "$HOME\.ssh\sshepherd-test-bad.pub" -ErrorAction SilentlyContinue
    $key = "$HOME\.ssh\sshepherd-test-k"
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

### C2. Start the agent if C1 found it stopped

Only if C1 stopped with "the agent is not running", start the agent, then run
C1 again:

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C3. Confirm the files are gone

Then confirm the files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-k", "$HOME\.ssh\sshepherd-test-k.pub", "$HOME\.ssh\sshepherd-test-bad.pub"
```

```text expected-result __reconstructed__
False
False
False
```

### C4. Next

Go on to [03. Note An Agent With No Keys](03-note-an-agent-with-no-keys.md).
