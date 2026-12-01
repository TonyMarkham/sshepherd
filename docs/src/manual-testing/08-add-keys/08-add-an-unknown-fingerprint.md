# 08. Add An Unknown Fingerprint

## Purpose

This test checks that `sshepherd keys add`, given a fingerprint that no key
file in your `.ssh` folder has, refuses with an error naming the folder and
the fingerprint and saying to give the key file's path instead. It passes when
the error matches, and the agent's keys are unchanged.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console. No elevated rights are needed.

## Setup

This test changes nothing.

The test uses the fingerprint `SHA256:` followed by 43 `A`s, the fingerprint
of no real key.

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

## Procedure

### 1. Add a fingerprint no key file has

```powershell shell-windows
sshepherd keys add SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA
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
no key file in C:\Users\tester\.ssh has the fingerprint SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA; give the key file's path instead
```

### 2. Check the error is on standard error

```powershell shell-windows
sshepherd keys add SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA 2>$null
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

Go on to [09. Add The Standard Key Files](09-add-the-standard-key-files.md).
