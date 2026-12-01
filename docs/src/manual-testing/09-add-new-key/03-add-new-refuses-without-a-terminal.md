# 03. Add New Refuses Without A Terminal

## Purpose

This test checks that `sshepherd keys add-new` refuses at once when there is
no terminal for `ssh-keygen` and `ssh-add` to ask for a passphrase at, before
anything is made. It passes when the no-terminal error shows straight away, no
key file is made, and the agent's keys are unchanged.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Record the keys the agent holds

Record the keys the agent holds now, so step 3 can check they are unchanged.
Keep this output.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints one line for each key the agent holds, or
> `The agent has no identities.`

### S2. Check the test key does not exist

Check that the test key `sshepherd-test-d` does not exist yet.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-d", "$HOME\.ssh\sshepherd-test-d.pub"
```

> [!WARNING]
>
> If either line prints `True`, a file is left from an earlier run: run this
> test's Cleanup, then start this Setup again.

```text expected-result __reconstructed__
False
False
```

## Procedure

### 1. Make and add a key with no terminal

Piping in empty input stands in for nobody at the keyboard.

```powershell shell-windows
"" | sshepherd keys add-new sshepherd-test-d
```

> [!NOTE]
>
> The line ends with one code location in square brackets, which the box leaves
> out because its file, line and column change with the code.
>
> The error shows at once, with no `ssh-keygen` output and no passphrase
> prompt. The line below is on standard error.

```text expected-result __reconstructed__
keys add-new needs a terminal to ask for a passphrase
```

### 2. Check no key file was made

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-d", "$HOME\.ssh\sshepherd-test-d.pub"
```

```text expected-result __reconstructed__
False
False
```

### 3. Confirm with Windows that the agent's keys are unchanged

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints the same lines Setup recorded.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the test key if a failed run made it

Take the test key out of the agent and delete its files, in case a failed run
made and added it. Setup checked that neither file existed before the test. If
the agent does not hold the key, `ssh-add` says it could not remove it, which
is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-d"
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
> not remove it, or nothing if the test key's files are already gone, as they
> are when step 1 passed.

### C2. Start the agent if C1 found it stopped

Only if C1 stopped because the agent is not running, start the agent, then run
C1 again.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C3. Confirm the files are gone

Then confirm the files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-d", "$HOME\.ssh\sshepherd-test-d.pub"
```

```text expected-result __reconstructed__
False
False
```

### C4. Confirm the agent holds what it did before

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

### C5. Next

Go on to [10. Remove Keys](../10-remove-keys/README.md).
