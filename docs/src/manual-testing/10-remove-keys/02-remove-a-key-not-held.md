# 02. Remove A Key Not Held

## Purpose

This test checks that `sshepherd keys remove`, given the fingerprint of a key
the agent does not hold, refuses with an error that says so and names
`sshepherd keys list`. It passes when the error matches, it is on standard
error, and the agent's keys are unchanged.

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

### S2. Make the test key

Make the test key `sshepherd-test-rn`, with no passphrase, using Windows' own
`ssh-keygen`. It is not added to the agent. This stops with an error, and
makes nothing, if a file of that name is already there. If it stops, nothing
has been changed: the file is left from an earlier run of this test, so run
this page's Cleanup, then start this Setup again.

This prints the new key's fingerprint, after `SHA256:`. Note it: steps 1 and
2 need it.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rn"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test rn'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> The fingerprint after `SHA256:` is different for every new key: yours shows
> in place of `Pq8Lm2Vx7Rt4Bn9Hc1Kd6Ws3Yf0Gj5Ze8Ua2Io7NbEs`, and the steps below
> show this one in place of yours.

```text expected-result __reconstructed__
256 SHA256:Pq8Lm2Vx7Rt4Bn9Hc1Kd6Ws3Yf0Gj5Ze8Ua2Io7NbEs sshepherd test rn (ED25519)
```

## Procedure

### 1. Remove the key the agent does not hold

Type the fingerprint you noted in Setup, including `SHA256:`, in place of the
one below.

```powershell shell-windows
sshepherd keys remove SHA256:Pq8Lm2Vx7Rt4Bn9Hc1Kd6Ws3Yf0Gj5Ze8Ua2Io7NbEs
```

> [!NOTE]
>
> Your key's fingerprint shows in place of the one below. The line ends with one
> code location in square brackets, which the box leaves out because its file,
> line and column change with the code.

```text expected-result __reconstructed__
the SSH agent does not hold SHA256:Pq8Lm2Vx7Rt4Bn9Hc1Kd6Ws3Yf0Gj5Ze8Ua2Io7NbEs; `sshepherd keys list` shows the keys it does
```

### 2. Check the error is on standard error

Run the same command with standard error hidden, typing your fingerprint in
place of the one below.

```powershell shell-windows
sshepherd keys remove SHA256:Pq8Lm2Vx7Rt4Bn9Hc1Kd6Ws3Yf0Gj5Ze8Ua2Io7NbEs 2>$null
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
> The same lines Setup recorded.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the test key and delete its files

Take the test key out of the agent, in case a failure added it, then delete
its files. Files named `sshepherd-test-…` are only ever made by these tests.
The key was never added, so `ssh-add` says it could not remove it, which is
fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rn"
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
> `ssh-add` prints a line starting `Could not remove identity`, since the agent
> never held the key. If a failure did add it, the line starts
> `Identity removed:` instead. If the test key's files are already gone,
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
Test-Path "$HOME\.ssh\sshepherd-test-rn", "$HOME\.ssh\sshepherd-test-rn.pub"
```

```text expected-result __reconstructed__
False
False
```

### C5. Next

Go on to [03. Remove By Key File](03-remove-by-key-file.md).
