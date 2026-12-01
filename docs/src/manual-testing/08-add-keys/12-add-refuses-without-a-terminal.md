# 12. Add Refuses Without A Terminal

## Purpose

This test checks that `sshepherd keys add`, for a key the agent does not hold,
refuses at once when there is no terminal for `ssh-add` to ask for a
passphrase at, rather than waiting forever. It passes when the no-terminal
error shows straight away, and the key is not in the agent.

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

Record the keys the agent holds now, so step 2 and Cleanup can be checked
against them. Keep this output.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints one line for each key the agent holds, or
> `The agent has no identities.`

### S2. Make the test key

Make the test key `sshepherd-test-t`, with no passphrase, using Windows' own
`ssh-keygen`. This stops with an error, and makes nothing, if a file of that
name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-t"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test t'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> The fingerprint after `SHA256:` is different for every new key: yours shows
> in place of the one below.

> [!WARNING]
>
> If it stopped, run the Cleanup of the last test you ran whose Cleanup you did
> not finish, then start this Setup again.

```text expected-result __reconstructed__
256 SHA256:Zn5rQb8wEk1yTc4hMv7aXs0dPj3gLu6oNi9fWe2tKmg sshepherd test t (ED25519)
```

## Procedure

### 1. Add the key with no terminal

Piping in empty input stands in for nobody at the keyboard. Even though this
key has no passphrase, sshepherd cannot tell that without reading the private
key, which it never does, so it needs a terminal.

```powershell shell-windows
"" | sshepherd keys add "$HOME\.ssh\sshepherd-test-t"
```

> [!NOTE]
>
> The line ends with one code location in square brackets, which the box leaves
> out because its file, line and column change with the code.
>
> The error shows at once, with no passphrase prompt and no `ssh-add` output.
> The line below is on standard error.

```text expected-result __reconstructed__
keys add needs a terminal to ask for a passphrase
```

### 2. Confirm with Windows that the key was not added

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints the same lines Setup recorded, with no line for
> `sshepherd test t`.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the test key

Take the test key out of the agent, in case a failed run added it, then delete
its files. Files named `sshepherd-test-…` are only ever made by these tests. If
the agent does not hold the key, `ssh-add` says it could not remove it, which
is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-t"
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
Test-Path "$HOME\.ssh\sshepherd-test-t", "$HOME\.ssh\sshepherd-test-t.pub"
```

```text expected-result __reconstructed__
False
False
```

### C5. Next

Go on to [13. Keys Survive A Restart](13-keys-survive-a-restart.md).
