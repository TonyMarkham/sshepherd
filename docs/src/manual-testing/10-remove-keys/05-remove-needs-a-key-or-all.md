# 05. Remove Needs A Key Or All

## Purpose

This test checks that leaving out the key in `sshepherd keys remove`, without
`--all`, never removes everything: it is an argument error that says a key is
needed. It passes when clap's usage error shows on standard error, and the
agent still holds every key it held before.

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

Make the test key `sshepherd-test-rr`, with no passphrase, using Windows' own
`ssh-keygen`, and add it to the agent with Windows' own `ssh-add`, so the agent
holds at least one key that a wrong removal would take. This stops with an
error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rr"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test rr'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`.

> [!WARNING]
>
> If it stopped, nothing has been changed: the file is left from an earlier run
> of this test, so run this page's Cleanup, then start this Setup again.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-rr (sshepherd test rr)
```

## Procedure

### 1. Run remove with no key

```powershell shell-windows
sshepherd keys remove
```

> [!NOTE]
>
> The error below is clap's own usage error, so it has no code location. `Usage:` names
> `sshepherd.exe`, the program the alias runs.

```text expected-result __reconstructed__
error: the following required arguments were not provided:
  <KEY>

Usage: sshepherd.exe keys remove <KEY>

For more information, try '--help'.
```

### 2. Check the error is on standard error

```powershell shell-windows
sshepherd keys remove 2>$null
```

> [!EXPECTED]
>
> Nothing is printed.

### 3. Confirm with Windows that nothing was removed

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The lines Setup recorded, plus one ending `sshepherd test rr (ED25519)`.
> If Setup printed `The agent has no identities.`, the test key's line is the
> only output.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the test key and delete its files

Take the test key out of the agent, then delete its files. Files named
`sshepherd-test-…` are only ever made by these tests. If the agent does not
hold the key, `ssh-add` says it could not remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rr"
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
Test-Path "$HOME\.ssh\sshepherd-test-rr", "$HOME\.ssh\sshepherd-test-rr.pub"
```

```text expected-result __reconstructed__
False
False
```

### C5. Next

Go on to [06. Remove Refuses A Key With All](06-remove-refuses-a-key-with-all.md).
