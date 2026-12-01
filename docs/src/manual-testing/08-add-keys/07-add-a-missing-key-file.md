# 07. Add A Missing Key File

## Purpose

This test checks that `sshepherd keys add`, given a path where there is no
private key file, refuses with an error naming the path and `keys list`,
without running `ssh-add`. It passes when the error matches, and the agent's
keys are unchanged.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console. No elevated rights are needed.

## Setup

This test changes nothing.

### S1. Check there is no file at the test's path

First check that there is no file at the path the test names.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-missing"
```

> [!WARNING]
>
> If it prints `True`, there is a file named `sshepherd-test-missing` in your
> `.ssh` folder. No test makes one, so it is not left from a test: do not move
> or delete it. Skip this test instead: go on to
> [08. Add An Unknown Fingerprint](08-add-an-unknown-fingerprint.md).

```text expected-result __reconstructed__
False
```

### S2. Record the keys the agent holds

Then record the keys the agent holds now, so step 3 can check they are
unchanged. Keep this output.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints one line for each key the agent holds, or
> `The agent has no identities.`

## Procedure

### 1. Add a key file that does not exist

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-missing"
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`. The line ends with one
> code location in square brackets, which the box leaves out because its file,
> line and column change with the code.
>
> No passphrase is asked for, and there is no `ssh-add` output. The line below
> is on standard error.

```text expected-result __reconstructed__
there is no private key file at C:\Users\tester\.ssh\sshepherd-test-missing; `sshepherd keys list` shows your key files
```

### 2. Check the error is on standard error

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-missing" 2>$null
```

> [!EXPECTED]
>
> This prints nothing, because the error goes to standard error.

### 3. Confirm with Windows that the agent's keys are unchanged

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints the same lines Setup recorded.

## Cleanup

### C1. Nothing to restore

This test changes nothing, so there is nothing to restore.

### C2. Next

Go on to [08. Add An Unknown Fingerprint](08-add-an-unknown-fingerprint.md).
