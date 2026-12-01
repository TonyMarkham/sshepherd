# 10. Generate Refuses Without A Terminal

## Purpose

This test checks that `sshepherd keys generate`, when its standard input is not
a terminal, refuses at once instead of letting `ssh-keygen` wait for a
passphrase nobody can type, and makes nothing. Piping in an empty string stands
in for "nobody at the keyboard". It passes when the error matches, the command
returns at once, and no key file exists afterwards.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Check the test key's names are free

Check that the test key's names are free. This stops with an error if a file of
that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-t"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    "$key is free"
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`.

> [!WARNING]
>
> If it stopped, run the Cleanup of the test that left the file, usually the
> last test you ran whose Cleanup you did not finish, then run the check again.

```text expected-result __reconstructed__
C:\Users\tester\.ssh\sshepherd-test-t is free
```

## Procedure

### 1. Generate with no terminal

The error should appear at once. No `ssh-keygen` prompt or message should
appear, and the console should not wait for input.

> [!CAUTION]
>
> If `ssh-keygen` runs anyway, prints `Generating public/private ed25519 key pair.`
> or a passphrase prompt, or the console waits, this step failed. Press
> Ctrl+C, so no key is written, then note the failure and go on to the next
> step. Cleanup deletes any key a failure made.

```powershell shell-windows
"" | sshepherd keys generate sshepherd-test-t
```

> [!NOTE]
>
> The line ends with one code location in square brackets, which the box leaves
> out because its file, line and column change with the code.

```text expected-result __reconstructed__
keys generate needs a terminal to ask for a passphrase
```

### 2. Check nothing was made

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-t", "$HOME\.ssh\sshepherd-test-t.pub"
```

```text expected-result __reconstructed__
False
False
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove any key a failure made

Take the test key out of the agent and delete its files, in case a failure made
them. Setup checked these names were free, and files named `sshepherd-test-…`
are only ever made by these tests. If nothing was made, this does nothing.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. If the agent is
not running, this stops with a message and deletes nothing.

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

### C3. Confirm the files are gone

Then confirm they are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-t", "$HOME\.ssh\sshepherd-test-t.pub"
```

```text expected-result __reconstructed__
False
False
```

### C4. Next

Go on to [08. Add Keys](../08-add-keys/README.md).
