# 03. Remove By Key File

## Purpose

This test checks that `sshepherd keys remove`, given one of a key's files,
either the private key or its `.pub`, takes that key out of the agent and
leaves both files where they are. It passes when each removal prints the
`removed` line, Windows' `ssh-add -l` no longer lists the key, and both files
still exist.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Record the keys the agent holds

Record the keys the agent holds now, so the test and Cleanup can be checked
against them. Keep what this prints.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or
> `The agent has no identities.`

### S2. Make the test key and add it to the agent

Make the test key `sshepherd-test-rk`, with no passphrase, using Windows' own
`ssh-keygen`, and add it to the agent with Windows' own `ssh-add`. This stops
with an error, and makes nothing, if a file of that name is already there. If
it stops, nothing has been changed: the file is left from an earlier run of
this test, so run this page's Cleanup, then start this Setup again.

The last line this prints holds the new key's fingerprint, after `SHA256:`.
Note it, to compare with the `removed` lines in steps 1 and 4.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rk"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test rk'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`. The fingerprint after
> `SHA256:` is different for every new key: yours shows in place of
> `Xw3Ub8Nq1Ke6Tz4Mj9Rp2Lc7Va5Hs0Fd3Gy8Bi1Ot6A`, and the steps below show this
> one in place of yours.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-rk (sshepherd test rk)
256 SHA256:Xw3Ub8Nq1Ke6Tz4Mj9Rp2Lc7Va5Hs0Fd3Gy8Bi1Ot6A sshepherd test rk (ED25519)
```

## Procedure

### 1. Remove the key by its private key file

```powershell shell-windows
sshepherd keys remove "$HOME\.ssh\sshepherd-test-rk"
```

> [!NOTE]
>
> Your key's fingerprint shows in place of the one below.

```text expected-result __reconstructed__
removed SHA256:Xw3Ub8Nq1Ke6Tz4Mj9Rp2Lc7Va5Hs0Fd3Gy8Bi1Ot6A sshepherd test rk (ssh-ed25519); it won't come back when the agent restarts
```

### 2. Confirm with Windows that the agent no longer holds the key

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines Setup recorded before the test key was made, with no line for
> `sshepherd test rk`.

### 3. Add the key back with Windows' ssh-add

This puts the key in the agent again, so the next step can remove it by its
`.pub` file.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" "$HOME\.ssh\sshepherd-test-rk"
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-rk (sshepherd test rk)
```

### 4. Remove the key by its public key file

```powershell shell-windows
sshepherd keys remove "$HOME\.ssh\sshepherd-test-rk.pub"
```

> [!NOTE]
>
> Your key's fingerprint shows in place of the one below.

```text expected-result __reconstructed__
removed SHA256:Xw3Ub8Nq1Ke6Tz4Mj9Rp2Lc7Va5Hs0Fd3Gy8Bi1Ot6A sshepherd test rk (ssh-ed25519); it won't come back when the agent restarts
```

### 5. Confirm with Windows that the agent no longer holds the key

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines Setup recorded before the test key was made, with no line for
> `sshepherd test rk`.

### 6. Confirm both key files are untouched

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-rk", "$HOME\.ssh\sshepherd-test-rk.pub"
```

```text expected-result __reconstructed__
True
True
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the test key and delete its files

Take the test key out of the agent, in case the test failed before removing
it, then delete its files. Files named `sshepherd-test-…` are only ever made by
these tests. If the agent does not hold the key, `ssh-add` says it could not
remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rk"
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

### C2. Start the agent if it is not running

Only if C1 stopped because the agent is not running: start the agent, then
run C1 again.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C3. Confirm the agent holds what it did before

Then confirm the agent holds what it did before.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!WARNING]
>
> If it lists a key Setup did not record, something other than this test added
> it while the test ran, since the removal block stops while the test key is
> still held: note which key it is in your report.

> [!EXPECTED]
>
> The same lines Setup recorded.

### C4. Confirm the test key's files are gone

Then confirm the test key's files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-rk", "$HOME\.ssh\sshepherd-test-rk.pub"
```

```text expected-result __reconstructed__
False
False
```

### C5. Next

Go on to [04. Remove A Damaged Key File](04-remove-a-damaged-key-file.md).
