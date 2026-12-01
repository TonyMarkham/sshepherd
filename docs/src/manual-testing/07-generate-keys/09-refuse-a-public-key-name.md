# 09. Refuse A Public Key Name

## Purpose

This test checks that `sshepherd keys generate` refuses a name ending in
`.pub`, saying to give the private key's name instead, and makes nothing. It
passes when the error matches and is on standard error, no `ssh-keygen` prompt
appears, and no file of that name exists afterwards.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Check the test key's names are free

Check that no file the command could make is there yet: neither the private key
and `.pub` the name points at, nor a key wrongly named after the `.pub`. This
stops with an error if one is already there.

```powershell shell-windows
& {
    foreach ($file in "sshepherd-test-y", "sshepherd-test-y.pub", "sshepherd-test-y.pub.pub") {
        if (Test-Path "$HOME\.ssh\$file") { throw "$HOME\.ssh\$file is left from an earlier test; run that test's Cleanup first" }
    }
    "the sshepherd-test-y names are free"
}
```

> [!WARNING]
>
> If it stopped, run the Cleanup of the test that left the file, usually the
> last test you ran whose Cleanup you did not finish, then run the check again.

```text expected-result __reconstructed__
the sshepherd-test-y names are free
```

## Procedure

### 1. Try to generate a key with a .pub name

No `ssh-keygen` prompt or message should appear before the error.

> [!CAUTION]
>
> If `ssh-keygen` runs anyway, it prints
> `Generating public/private ed25519 key pair.` and asks for a passphrase.
> That means this step failed. Press Ctrl+C at the prompt, so no key is
> written, then note the failure and go on to the next step. Cleanup deletes
> any key a failure made.

```powershell shell-windows
sshepherd keys generate sshepherd-test-y.pub
```

> [!NOTE]
>
> The line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code. The name
> shows as you typed it.

```text expected-result __reconstructed__
sshepherd-test-y.pub names a public key; give the private key's name, without .pub, and the .pub is made beside it
```

### 2. Check the error is on standard error

`2>$null` hides what goes to standard error, so the error from step 1 does not
show.

> [!CAUTION]
>
> If `ssh-keygen` runs anyway and asks for a passphrase, this step failed.
> Press Ctrl+C at the prompt, so no key is written, then note the failure and
> go on to the next step.

```powershell shell-windows
sshepherd keys generate sshepherd-test-y.pub 2>$null
```

> [!EXPECTED]
>
> Nothing is printed.

### 3. Check nothing was made

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-y", "$HOME\.ssh\sshepherd-test-y.pub", "$HOME\.ssh\sshepherd-test-y.pub.pub"
```

```text expected-result __reconstructed__
False
False
False
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove any key a failure made

Take any key a failure made out of the agent, then delete its files. Setup
checked these names were free, and files named `sshepherd-test-…` are only ever
made by these tests. A wrongly made key would be `sshepherd-test-y.pub` with
`sshepherd-test-y.pub.pub` beside it, or `sshepherd-test-y` with
`sshepherd-test-y.pub`; this checks both, the first one first. If nothing was
made, this does nothing.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. If the agent is
not running, this stops with a message and deletes nothing.

```powershell shell-windows
& {
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    foreach ($key in "$HOME\.ssh\sshepherd-test-y.pub", "$HOME\.ssh\sshepherd-test-y") {
        if (Test-Path "$key.pub") {
            if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the test key can't be removed from it; run ``sshepherd start``, then this block again" }
            & "$openssh\ssh-add.exe" -d "$key.pub"
            $fingerprint = (& "$openssh\ssh-keygen.exe" -lf "$key.pub").Split(' ')[1]
            if ((& "$openssh\ssh-add.exe" -l) -match [regex]::Escape($fingerprint)) { throw "the agent still holds $fingerprint, so the key files were kept" }
            Remove-Item $key, "$key.pub" -ErrorAction SilentlyContinue
        }
    }
}
```

> [!EXPECTED]
>
> This prints one line from `ssh-add`, saying it removed the test key or
> could not remove it, or nothing if the test key's files are already gone.

### C2. Start the agent, only if C1 stopped

Only if C1 stopped with "the agent is not running", start the agent, then run
C1 again:

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C3. Confirm none of the files is there

Then confirm none is there.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-y", "$HOME\.ssh\sshepherd-test-y.pub", "$HOME\.ssh\sshepherd-test-y.pub.pub"
```

```text expected-result __reconstructed__
False
False
False
```

### C4. Next

Go on to [10. Generate Refuses Without A Terminal](10-generate-refuses-without-a-terminal.md).
