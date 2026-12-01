# 02. Add A Key Already Held

## Purpose

This test checks that `sshepherd keys add`, given a key the agent already
holds, says so and skips it without running `ssh-add`, so nobody types a
passphrase for nothing. It passes when the already-holds message shows, no
`ssh-add` output appears, and the message still shows with no terminal to ask
at.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [01. Add By Private Key File](01-add-by-private-key-file.md) has passed.
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Record the keys the agent holds

Record the keys the agent holds now, so Cleanup can be checked against them.
Keep this output.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints one line for each key the agent holds, or
> `The agent has no identities.`

### S2. Make the test key and add it to the agent

Make the test key `sshepherd-test-h`, with no passphrase, using Windows' own
`ssh-keygen`, then add it to the agent with Windows' own `ssh-add`. This stops
with an error, and makes nothing, if a file of that name is already there. Note
the fingerprint it prints, after `SHA256:`: the steps below use it.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-h"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test h'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`. The fingerprint after
> `SHA256:` is different for every new key. Yours shows in place of
> `pR4wTz8mKc2VnY6hQe0LbXs9JdU3fGa7oNiE1uWlCtM`, here and in the steps below.

> [!WARNING]
>
> If it stopped, run the Cleanup of the last test you ran whose Cleanup you did
> not finish, then start this Setup again.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-h (sshepherd test h)
256 SHA256:pR4wTz8mKc2VnY6hQe0LbXs9JdU3fGa7oNiE1uWlCtM sshepherd test h (ED25519)
```

## Procedure

### 1. Add the key the agent already holds

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-h"
```

> [!NOTE]
>
> Your key's fingerprint shows in place of the one below. There is no
> `Identity added:` line and no passphrase prompt, because `ssh-add` does not
> run.

```text expected-result __reconstructed__
the SSH agent already holds SHA256:pR4wTz8mKc2VnY6hQe0LbXs9JdU3fGa7oNiE1uWlCtM sshepherd test h (ssh-ed25519)
```

### 2. Check the message is on standard output

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-h" 2>$null
```

> [!NOTE]
>
> Your key's fingerprint shows in place of the one below. The line still shows
> with `2>$null`, because it is a result, which goes to standard output.

```text expected-result __reconstructed__
the SSH agent already holds SHA256:pR4wTz8mKc2VnY6hQe0LbXs9JdU3fGa7oNiE1uWlCtM sshepherd test h (ssh-ed25519)
```

### 3. Add it again with no terminal

Piping in empty input stands in for nobody at the keyboard.

```powershell shell-windows
"" | sshepherd keys add "$HOME\.ssh\sshepherd-test-h"
```

> [!NOTE]
>
> Your key's fingerprint shows in place of the one below. A key the agent
> already holds needs no passphrase, so the command does not need a terminal:
> there is no `keys add needs a terminal to ask for a passphrase` error.

```text expected-result __reconstructed__
the SSH agent already holds SHA256:pR4wTz8mKc2VnY6hQe0LbXs9JdU3fGa7oNiE1uWlCtM sshepherd test h (ssh-ed25519)
```

### 4. Confirm with Windows that the agent holds the key once

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints every key line Setup recorded, plus exactly one more line, the
> same line Setup's `ssh-keygen` printed for the test key: `256`, your
> fingerprint, then `sshepherd test h (ED25519)`. If Setup recorded
> `The agent has no identities.`, that new line is the only output.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the test key

Take the test key out of the agent, then delete its files. Files named
`sshepherd-test-…` are only ever made by these tests. If the agent does not
hold the key, `ssh-add` says it could not remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-h"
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
> This prints one line from `ssh-add`, saying it removed the test key or could
> not remove it, or nothing if the test key's files are already gone.

### C2. Start the agent if C1 stopped

Only if C1 stopped because the agent is not running, start the agent, then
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
> If the agent lists a key Setup did not record, something other than this test
> added it while the test ran, since the removal block in C1 stops while the
> test key is still held: note which key it is in your report.

> [!EXPECTED]
>
> This prints the same lines Setup recorded.

### C4. Confirm the test key's files are gone

Then confirm the test key's files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-h", "$HOME\.ssh\sshepherd-test-h.pub"
```

```text expected-result __reconstructed__
False
False
```

### C5. Next

Go on to [03. Add By Fingerprint](03-add-by-fingerprint.md).
