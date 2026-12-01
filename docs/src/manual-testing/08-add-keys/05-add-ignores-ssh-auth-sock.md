# 05. Add Ignores SSH_AUTH_SOCK

## Purpose

This test checks that `sshepherd keys add` puts the key into the agent it
checked, the Windows service at `\\.\pipe\openssh-ssh-agent`, even when
`SSH_AUTH_SOCK` in the console points somewhere else, here a pipe where no
agent is. It passes when the key is added rather than refused, and Windows'
`ssh-add -l`, run with the variable removed, shows the Windows agent holding
it.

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

### S2. Make the test key

Make the test key `sshepherd-test-s`, with no passphrase, using Windows' own
`ssh-keygen`. This stops with an error, and makes nothing, if a file of that
name is already there. Note the fingerprint it prints, after `SHA256:`: the
steps below use it.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-s"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test s'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> The fingerprint after `SHA256:` is different for every new key. Yours shows
> in place of `Tc6hWm1qRz9vBy4kNs7aLe2xJg0pDu5fOi3tKw8nYvQ`, here and in the
> steps below.

> [!WARNING]
>
> If it stopped, run the Cleanup of the last test you ran whose Cleanup you did
> not finish, then start this Setup again.

```text expected-result __reconstructed__
256 SHA256:Tc6hWm1qRz9vBy4kNs7aLe2xJg0pDu5fOi3tKw8nYvQ sshepherd test s (ED25519)
```

## Procedure

### 1. Point SSH_AUTH_SOCK at a pipe where no agent is

This lasts until step 4 removes it, or until you close the console.

```powershell shell-windows
$env:SSH_AUTH_SOCK = '\\.\pipe\sshepherd-test-nothing'
```

> [!EXPECTED]
>
> This prints nothing.

### 2. Check that Windows' ssh-add now finds no agent

Windows' own `ssh-add` follows `SSH_AUTH_SOCK`, so with it set this way it
cannot reach the Windows agent.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result __reconstructed__
Error connecting to agent: No such file or directory
```

### 3. Add the key with SSH_AUTH_SOCK still set

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-s"
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`, and your key's
> fingerprint in place of the one below.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-s (sshepherd test s)
added SHA256:Tc6hWm1qRz9vBy4kNs7aLe2xJg0pDu5fOi3tKw8nYvQ sshepherd test s (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it
```

### 4. Remove the variable

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK
```

> [!EXPECTED]
>
> This prints nothing.

### 5. Confirm with Windows that the Windows agent holds the key

With `SSH_AUTH_SOCK` gone, Windows' `ssh-add` talks to
`\\.\pipe\openssh-ssh-agent` again.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints every key line Setup recorded, plus one more line, the same line
> Setup printed for the test key: `256`, your fingerprint, then
> `sshepherd test s (ED25519)`. If Setup recorded
> `The agent has no identities.`, that new line is the only output.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the variable and the test key

Remove `SSH_AUTH_SOCK` if it is still set, take the test key out of the agent,
then delete its files. Files named `sshepherd-test-…` are only ever made by
these tests. If the agent does not hold the key, `ssh-add` says it could not
remove it, which is fine.

The variable is removed first, so Windows' `ssh-add` reaches the Windows agent.
The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
stops with a message and deletes nothing.

```powershell shell-windows
& {
    Remove-Item Env:SSH_AUTH_SOCK -ErrorAction SilentlyContinue
    $key = "$HOME\.ssh\sshepherd-test-s"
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

### C3. Confirm the variable is gone

Then confirm the variable is gone.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

> [!EXPECTED]
>
> This prints nothing.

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

### C5. Confirm the test key's files are gone

Then confirm the test key's files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-s", "$HOME\.ssh\sshepherd-test-s.pub"
```

```text expected-result __reconstructed__
False
False
```

### C6. Next

Go on to [06. Add With A Wrong Passphrase](06-add-with-a-wrong-passphrase.md).
