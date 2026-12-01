# 01. Lock Is Unsupported

> [!CAUTION]
>
> **Step 2 can't pass yet.** The
> [`keys lock` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-lock)
> puts the prompts on standard error, but today sshepherd writes them straight
> to the console, so hiding standard error does not hide them. Run step 2
> anyway and note it as failed, because the prompts still show, but check that
> the error line disappears, which shows the error is on standard error.

## Purpose

This test checks that `sshepherd keys lock`, on the Windows agent, asks for a
new passphrase twice without showing it, then refuses plainly with
`the SSH agent doesn't support locking`, because the Windows agent hangs up
when asked to lock. It passes when the prompts and the error match, the
prompts and the error are on standard error, and the agent still lists its
keys afterwards.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).

## Setup

The agent cannot be locked, so this test changes nothing in the agent when it
passes.

### S1. Record the keys the agent holds

Record the keys the agent lists now, so Cleanup can be checked against them.
Keep what this prints.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or
> `The agent has no identities.`

### S2. Make the test key and add it to the agent

Make the test key `sshepherd-test-lu`, with no passphrase, using Windows' own
`ssh-keygen`, and add it to the agent with Windows' own `ssh-add`, so the agent
holds at least one key and a lock that did take hold would show. This stops
with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-lu"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test lu'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`.

> [!WARNING]
>
> If it stopped, nothing has been changed: the file is left from an earlier run
> of this test, so run this page's Cleanup, then start this Setup again.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-lu (sshepherd test lu)
```

## Procedure

### 1. Lock the agent

This test uses one passphrase throughout: `sshepherd-test`. Type it at both
prompts here, at both in step 2, at both of `ssh-add`'s prompts
in step 3, and at the prompt in Cleanup if you run its unlock command. What
you type does not show. The second prompt appears only after you press Enter
at the first.

```powershell shell-windows
sshepherd keys lock
```

> [!NOTE]
>
> The last line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code. Each
> prompt ends with a space and waits on the same line.

```text expected-result __reconstructed__
Passphrase to lock the SSH agent: 
Type it again: 
the SSH agent doesn't support locking
```

### 2. Check the prompts and the error are on standard error

Run the command again with standard error hidden, and type `sshepherd-test`
at both prompts.

> [!CAUTION]
>
> **This step can't pass yet.** The
> [`keys lock` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-lock)
> puts the prompts on standard error, and the error goes there too, so with
> standard error hidden nothing should be printed. Today the `rpassword`
> library sshepherd uses writes its prompts straight to the console, so both
> prompts still show and only the error line disappears. Run this step anyway
> and note it as failed, but check that the error line disappears, which shows
> the error is on standard error.

```powershell shell-windows
sshepherd keys lock 2>$null
```

> [!NOTE]
>
> The box shows what sshepherd prints today, not what the definition wants,
> which is nothing at all.

```text expected-result __reconstructed__
Passphrase to lock the SSH agent: 
Type it again: 
```

### 3. Confirm the refusal comes from the agent

Windows' own `ssh-add` fails to lock the agent too. Type `sshepherd-test` at
both of its prompts. What you type does not show.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -x
```

> [!NOTE]
>
> The reason after `Failed to lock agent: ` comes from OpenSSH's own code, not
> sshepherd's, and may be worded differently in your version of Windows'
> OpenSSH. What matters is that the last line starts `Failed to lock agent`,
> and that there is no `Agent locked.` line.

```text expected-result __reconstructed__
Enter lock password: 
Again: 
Failed to lock agent: communication with agent failed
```

### 4. Confirm the agent still works

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The lines Setup recorded, plus one ending `sshepherd test lu (ED25519)`. If
> Setup printed `The agent has no identities.`, the test key's line is the
> only output. A locked agent would list no keys at all.

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> If another SSH agent is running, such as Pageant, an `also found:` line for
> it comes between these two lines.

```text expected-result __reconstructed__
running (automatic) at \\.\pipe\openssh-ssh-agent
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Check whether the agent is locked

If step 4 did not run, check now with Windows' own `ssh-add -l` whether the
agent is locked: it is when Setup added the test key and this lists no line
for `sshepherd test lu`.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The lines Setup recorded, plus one ending `sshepherd test lu (ED25519)`. If
> Setup printed `The agent has no identities.`, the test key's line is the
> only output.

### C2. Unlock the agent if it was locked

Run this step only if the agent was locked by step 1, 2 or 3: Setup added the
test key, and step 4 or C1 listed no line for `sshepherd test lu`. Skip it
when the test key was listed, or Setup never added it. It unlocks the agent
with Windows' own `ssh-add`: type `sshepherd-test` at its prompt. What you
type does not show.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -X
```

```text expected-result __reconstructed__
Enter lock password: 
Agent unlocked.
```

### C3. Remove the test key

Take the test key out of the agent and delete its files. Files named
`sshepherd-test-…` are only ever made by these tests. The Windows agent keeps
its keys while it is stopped, so the files are deleted only once the agent is
running and no longer holds the key. Otherwise this stops with a message and
deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-lu"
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
> `ssh-add` prints a line starting `Identity removed:` with the test key's
> file, or, if the agent did not hold the key, a line starting
> `Could not remove identity`. If the test key's files are already gone,
> nothing is printed.

### C4. Start the agent if C3 stopped

Only if C3 stopped because the agent is not running: start the agent, then
run C3 again.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C5. Confirm the test key's files are gone

Confirm the test key's files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-lu", "$HOME\.ssh\sshepherd-test-lu.pub"
```

```text expected-result __reconstructed__
False
False
```

### C6. Confirm the agent holds what it did before

Confirm the agent holds what it did before.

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

### C7. Next

Go on to [02. Lock Refuses An Empty Passphrase](02-lock-refuses-an-empty-passphrase.md).
