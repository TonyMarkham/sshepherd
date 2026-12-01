# 08. Refuse An Existing Key File

## Purpose

This test checks that `sshepherd keys generate` refuses a name whose key files
already exist, before `ssh-keygen` asks anything, so no file is ever written
over. It passes when the error matches and is on standard error, no
`ssh-keygen` prompt appears, the refusal comes even with no terminal, and both
existing files are unchanged.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Make the test key and record its hashes

Make the test key `sshepherd-test-x`, with no passphrase, using Windows' own
`ssh-keygen`, then record a hash of each of its files, so you can check nothing
changes them. This stops with an error, and makes nothing, if a file of that
name is already there. If it stops, run the Cleanup of the test that left the
file, usually the last test you ran whose Cleanup you did not finish, then run
this again.

Keep the two hashes it prints: step 4 compares them.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-x"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test x'
    Get-FileHash $key, "$key.pub" | Select-Object Hash, Path
}
```

> [!NOTE]
>
> The hashes are different for every new key, and your home folder shows in
> place of `C:\Users\tester`.

```text expected-result __reconstructed__
Hash                                                             Path
----                                                             ----
3F9C1A7E5B2D8046C1E97A3B5D0F4C2E8A6B1D9F7C3E5A0B2D4F6E8C1A3B5D7F C:\Users\tester\.ssh\sshepherd-test-x
A1C3E5F7092B4D6F81A3C5E7092B4D6F8A0C2E4F6B1D3F5A7C9E0B2D4F6A8C0E C:\Users\tester\.ssh\sshepherd-test-x.pub
```

## Procedure

### 1. Try to generate a key with the same name

No `ssh-keygen` prompt or message should appear before the error.

> [!CAUTION]
>
> If `ssh-keygen` runs anyway, it asks whether to write over the existing
> file, ending `Overwrite (y/n)?`. That prompt means this step failed. Type
> `n` and press Enter, so the test key is not written over, then note the
> failure and go on to the next step.

```powershell shell-windows
sshepherd keys generate sshepherd-test-x
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`.
>
> The line ends with one code location in square brackets, which the box leaves
> out because its file, line and column change with the code.

```text expected-result __reconstructed__
C:\Users\tester\.ssh\sshepherd-test-x already exists, so no key was made; give the new key another name, such as `github`
```

### 2. Check the error is on standard error

`2>$null` hides what goes to standard error, so the error from step 1 does not
show.

> [!CAUTION]
>
> If `ssh-keygen` runs anyway and asks `Overwrite (y/n)?`, this step failed.
> Type `n` and press Enter, so the test key is not written over, then note the
> failure and go on to the next step.

```powershell shell-windows
sshepherd keys generate sshepherd-test-x 2>$null
```

> [!EXPECTED]
>
> Nothing is printed.

### 3. Check the refusal comes before the terminal check

With no terminal, the existing file is still what is refused, rather than the
missing terminal.

```powershell shell-windows
"" | sshepherd keys generate sshepherd-test-x
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`.
>
> The line ends with one code location in square brackets, which the box leaves
> out because its file, line and column change with the code.

> [!WARNING]
>
> If it prints `keys generate needs a terminal to ask for a passphrase`
> instead, this step failed: note it, and go on to the next step.

```text expected-result __reconstructed__
C:\Users\tester\.ssh\sshepherd-test-x already exists, so no key was made; give the new key another name, such as `github`
```

### 4. Check both files are unchanged

```powershell shell-windows
Get-FileHash "$HOME\.ssh\sshepherd-test-x", "$HOME\.ssh\sshepherd-test-x.pub" | Select-Object Hash, Path
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`, and the same two hashes
> Setup printed in place of the ones below.

```text expected-result __reconstructed__
Hash                                                             Path
----                                                             ----
3F9C1A7E5B2D8046C1E97A3B5D0F4C2E8A6B1D9F7C3E5A0B2D4F6E8C1A3B5D7F C:\Users\tester\.ssh\sshepherd-test-x
A1C3E5F7092B4D6F81A3C5E7092B4D6F8A0C2E4F6B1D3F5A7C9E0B2D4F6A8C0E C:\Users\tester\.ssh\sshepherd-test-x.pub
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the test key from the agent and delete its files

Take the test key out of the agent, in case a failure added it, then delete its
files. Files named `sshepherd-test-…` are only ever made by these tests. If the
agent does not hold the key, `ssh-add` says it could not remove it, which is
fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. If the agent is
not running, this stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-x"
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

Then confirm the files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-x", "$HOME\.ssh\sshepherd-test-x.pub"
```

```text expected-result __reconstructed__
False
False
```

### C4. Next

Go on to [09. Refuse A Public Key Name](09-refuse-a-public-key-name.md).
