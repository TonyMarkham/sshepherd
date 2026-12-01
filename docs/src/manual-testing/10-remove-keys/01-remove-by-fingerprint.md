# 01. Remove By Fingerprint

## Purpose

This test checks that `sshepherd keys remove`, given a key's fingerprint as
`keys list` shows it, takes that key out of the agent and says so, with the
note that on Windows it won't come back when the agent restarts. It passes when
the message matches, Windows' `ssh-add -l` no longer lists the key, and the
key's files are still there.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Record the keys the agent holds

Record the keys the agent holds now, so Cleanup can be checked against them.
Keep what this prints.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or
> `The agent has no identities.`

### S2. Make the test key and add it to the agent

Make the test key `sshepherd-test-rf`, with no passphrase, using Windows' own
`ssh-keygen`, and add it to the agent with Windows' own `ssh-add`. This stops
with an error, and makes nothing, if a file of that name is already there. If
it stops, nothing has been changed: the file is left from an earlier run of
this test, so run this page's Cleanup, then start this Setup again.

The last line this prints holds the new key's fingerprint, after `SHA256:`.
Note it: steps 1 and 2 need it.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rf"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test rf'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`. The fingerprint after
> `SHA256:` is different for every new key: yours shows in place of
> `kT4pW9xZ2mQ7vB1nR8cY5hL3sJ6dF0gA2eU9iO4wXqM`, and the steps below show this
> one in place of yours.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-rf (sshepherd test rf)
256 SHA256:kT4pW9xZ2mQ7vB1nR8cY5hL3sJ6dF0gA2eU9iO4wXqM sshepherd test rf (ED25519)
```

## Procedure

### 1. Remove the key by its fingerprint

Type the fingerprint you noted in Setup, including `SHA256:`, in place of the
one below.

```powershell shell-windows
sshepherd keys remove SHA256:kT4pW9xZ2mQ7vB1nR8cY5hL3sJ6dF0gA2eU9iO4wXqM
```

> [!NOTE]
>
> Your key's fingerprint shows in place of the one below.

```text expected-result __reconstructed__
removed SHA256:kT4pW9xZ2mQ7vB1nR8cY5hL3sJ6dF0gA2eU9iO4wXqM sshepherd test rf (ssh-ed25519); it won't come back when the agent restarts
```

### 2. Confirm with Windows that the agent no longer holds the key

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines Setup recorded before the test key was made. There is no line
> with the test key's fingerprint or `sshepherd test rf`.

### 3. Confirm the key files are untouched

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-rf", "$HOME\.ssh\sshepherd-test-rf.pub"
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
    $key = "$HOME\.ssh\sshepherd-test-rf"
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
Test-Path "$HOME\.ssh\sshepherd-test-rf", "$HOME\.ssh\sshepherd-test-rf.pub"
```

```text expected-result __reconstructed__
False
False
```

### C5. Next

Go on to [02. Remove A Key Not Held](02-remove-a-key-not-held.md).
