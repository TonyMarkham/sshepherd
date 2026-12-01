# 04. Remove A Damaged Key File

> [!CAUTION]
>
> **Step 1 can't pass yet.** The
> [`keys remove` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-remove)
> refuses a key file that can't be read with
> `failed to read the public key file {path}: {reason}`, ending with one code
> location. Today sshepherd prints
> `skipped {path}: it is not an OpenSSH public key file` instead, ending with
> two code locations. Run step 1 anyway, because step 2 checks that it removed
> nothing; its output won't match the definition, so note step 1 as failed.

## Purpose

This test checks that `sshepherd keys remove`, given a `.pub` file that is not
an OpenSSH public key, refuses with the error the
[`keys remove` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-remove)
gives for a key file that can't be read, and removes nothing. It passes when
the error matches the definition, ends with one code location, and the
agent's keys are unchanged.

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

### S2. Make the damaged file

Make the damaged file `sshepherd-test-rd.pub`, holding text that is not a
public key. This stops with an error, and makes nothing, if a file of that name
is already there.

```powershell shell-windows
& {
    $file = "$HOME\.ssh\sshepherd-test-rd.pub"
    if (Test-Path $file) { throw "$file is left from an earlier test; run that test's Cleanup first" }
    Set-Content $file 'not a key'
    Get-Content $file
}
```

> [!WARNING]
>
> If it stopped, nothing has been changed: the file is left from an earlier run
> of this test, so run this page's Cleanup, then start this Setup again.

```text expected-result __reconstructed__
not a key
```

## Procedure

### 1. Remove by the damaged file

> [!CAUTION]
>
> **This step can't pass yet.** The
> [`keys remove` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-remove)
> wants one line on standard error,
> `failed to read the public key file {path}: {reason}`, with the damaged
> file's path and the reason, then one code location in square brackets.
> Today sshepherd prints the line in the box below instead, followed by two
> code locations. Run it anyway, because step 2 needs it, and note this step
> as failed.

```powershell shell-windows
sshepherd keys remove "$HOME\.ssh\sshepherd-test-rd.pub"
```

> [!NOTE]
>
> The box shows what sshepherd prints today, not what the definition wants.
>
> Your home folder shows in place of `C:\Users\tester`. The line ends with two
> code locations in square brackets, which the box leaves out because their
> file, line and column change with the code.

```text expected-result __reconstructed__
skipped C:\Users\tester\.ssh\sshepherd-test-rd.pub: it is not an OpenSSH public key file
```

### 2. Confirm with Windows that nothing was removed

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines Setup recorded.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Delete the damaged file

Delete the damaged file. Files named `sshepherd-test-…` are only ever made by
these tests.

```powershell shell-windows
Remove-Item "$HOME\.ssh\sshepherd-test-rd.pub" -ErrorAction SilentlyContinue
```

> [!EXPECTED]
>
> Nothing is printed.

### C2. Confirm the file is gone and the agent is as it was

Then confirm the file is gone and the agent holds what it did before.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-rd.pub"
```

```text expected-result __reconstructed__
False
```

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines Setup recorded.

### C3. Next

Go on to [05. Remove Needs A Key Or All](05-remove-needs-a-key-or-all.md).
