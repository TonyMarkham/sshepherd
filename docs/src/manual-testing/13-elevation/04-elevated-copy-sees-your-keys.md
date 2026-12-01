# 04. The Elevated Copy Sees Your Keys

## Purpose

This test checks that a command run with `--elevate` works with your own keys:
the elevated copy runs as you, so it reads your `.ssh` folder and the agent
gives it the keys you added, not another account's. It uses `keys list`, with a
test key in the agent. It passes when `keys list --elevate` shows exactly the
rows `keys list` shows, including the test key as `in agent`.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [02. Output Appears In The Same Console](02-output-in-the-same-console.md) has
  passed.
- [01. List Key Files And Agent Keys](../06-list-keys/01-list-key-files-and-agent-keys.md)
  has passed: this test compares `keys list` output with and without
  `--elevate`.
- `SSH_AUTH_SOCK` not set in this console, so Windows' own `ssh-add` talks to
  the Windows agent.
- An ordinary console. Step 2 gets administrator rights through `--elevate`
  and a UAC prompt.

## Setup

### S1. Check this console is not elevated

Check that this console is not elevated: in an elevated console `--elevate`
runs the command without starting an elevated copy, and the test means nothing.

```powershell shell-windows
([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
```

> [!WARNING]
>
> If it prints `True`, close this console, open an ordinary one, change to the
> root of the repository, set the `sshepherd` alias as
> [Before You Start](../README.md#before-you-start) says, and check again. Do
> not go on until it prints `False`.

```text expected-result __reconstructed__
False
```

### S2. Record the keys the agent holds

Record the keys the agent holds now, so Cleanup can be checked against them.
Keep this output.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or
> `The agent has no identities.`

### S3. Make the test key and add it to the agent

Make the test key `sshepherd-test-v`, with no passphrase, and add it to the
agent, using Windows' own `ssh-keygen` and `ssh-add`, then note the fingerprint
it prints. This stops with an error, and makes nothing, if a file of that name
is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-v"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test v'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`. The fingerprint after
> `SHA256:` is different for every new key, so yours shows in place of
> `Lk2PqW8xRz5nT0vYb3cJm7sDf9gHa1eUiOo4KyN6wQE`, here and in the steps below.

> [!WARNING]
>
> If it stopped, the files are left from an earlier run of this test: run this
> page's Cleanup, then start this Setup again.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-v (sshepherd test v)
256 SHA256:Lk2PqW8xRz5nT0vYb3cJm7sDf9gHa1eUiOo4KyN6wQE sshepherd test v (ED25519)
```

## Procedure

### 1. List the keys without elevate

Keep this output: step 2 is checked against it.

```powershell shell-windows
sshepherd keys list
```

> [!NOTE]
>
> Your home folder and fingerprint show in place of the ones below.
>
> One row for each key file in your `.ssh` folder and each key the agent
> holds.
>
> Among them is the row below, for the test key.

```text expected-result __reconstructed__
in agent      SHA256:Lk2PqW8xRz5nT0vYb3cJm7sDf9gHa1eUiOo4KyN6wQE sshepherd test v (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-v
```

### 2. List the keys with elevate

> [!CAUTION]
>
> `--elevate` shows a UAC prompt: approve it. If you decline it, sshepherd
> prints `the administrator prompt was declined` instead of the rows: run the
> command again, and approve the prompt.

```powershell shell-windows
sshepherd keys list --elevate
```

> [!EXPECTED]
>
> Exactly the rows step 1 printed, in the same order, with the same files
> under your own `.ssh` folder, and the test key still `in agent`. No
> `could not find your home folder` message appears.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the test key

Take the test key out of the agent, then delete its files. Files named
`sshepherd-test-…` are only ever made by these tests. If the agent does not
hold the key, `ssh-add` says it could not remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
block stops with a message that says the agent is not running, and deletes
nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-v"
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
> When the test key's files are there and the block does not stop, the only
> line it prints is `ssh-add` saying it removed the key, or that it could not.
> When the files are already gone, it prints nothing.

### C2. Start the agent if C1 stopped

Only if C1 stopped with the message that the agent is not running, run this,
then run C1 again:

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
Test-Path "$HOME\.ssh\sshepherd-test-v", "$HOME\.ssh\sshepherd-test-v.pub"
```

```text expected-result __reconstructed__
False
False
```

### C5. Next

Go on to [05. No Prompt When Already An Administrator](05-no-prompt-when-already-admin.md).
