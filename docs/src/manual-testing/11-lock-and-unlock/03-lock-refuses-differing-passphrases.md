# 03. Lock Refuses Differing Passphrases

> [!CAUTION]
>
> **Step 2 can't pass yet.** The
> [`keys lock` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-lock)
> puts the prompts on standard error, but today sshepherd writes them straight
> to the console, so hiding standard error does not hide them. Run step 2
> anyway and note it as failed, because the prompts still show, but check that
> the error line disappears, which shows the error is on standard error.

## Purpose

This test checks that `sshepherd keys lock` refuses two passphrases that
differ, so a typing mistake cannot lock the agent with a passphrase nobody
knows. It passes when both prompts appear, the error matches, the prompts and
the error are on standard error, and the agent still lists its keys.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).

## Setup

Differing passphrases are refused before anything is sent to the agent, so
this test changes nothing in the agent when it passes.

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

Make the test key `sshepherd-test-ld`, with no passphrase, using Windows' own
`ssh-keygen`, and add it to the agent with Windows' own `ssh-add`, so the agent
holds at least one key and a lock that did take hold would show. This stops
with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-ld"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test ld'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`.

> [!WARNING]
>
> If it stopped, nothing has been changed: the file is left from an earlier run
> of this test or of
> [05. List Keys With A Disabled Agent](../06-list-keys/05-list-keys-with-a-disabled-agent.md),
> which uses the same name, so run the Cleanup of the one you ran last, then
> start this Setup again.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-ld (sshepherd test ld)
```

## Procedure

### 1. Lock with two different passphrases

This test uses the same two passphrases throughout. Type `sshepherd-test-one`
at the first prompt and `sshepherd-test-two` at the second, here and in step
2. If Cleanup needs a passphrase, it is `sshepherd-test-one`. What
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
the two passphrases differ, so the SSH agent was not locked
```

### 2. Check the prompts and the error are on standard error

Run the command again with standard error hidden, and type
`sshepherd-test-one` at the first prompt and `sshepherd-test-two` at the
second, as in step 1.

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

### 3. Confirm the agent is not locked

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The lines Setup recorded, plus one ending `sshepherd test ld (ED25519)`. If
> Setup printed `The agent has no identities.`, the test key's line is the
> only output. A locked agent would list no keys at all.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Check whether the agent is locked

If step 3 did not run, check now with Windows' own `ssh-add -l` whether the
agent is locked: it is when Setup added the test key and this lists no line
for `sshepherd test ld`.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The lines Setup recorded, plus one ending `sshepherd test ld (ED25519)`. If
> Setup printed `The agent has no identities.`, the test key's line is the
> only output.

### C2. Unlock the agent if it was locked

Run this step only if the agent was locked: Setup added the test key, and
step 3 or C1 listed no line for `sshepherd test ld`. Skip it when the test key
was listed, or Setup never added it. It unlocks the agent with Windows' own
`ssh-add`: type the first passphrase you typed, `sshepherd-test-one`, at its
prompt. What you type does not show.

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
    $key = "$HOME\.ssh\sshepherd-test-ld"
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
Test-Path "$HOME\.ssh\sshepherd-test-ld", "$HOME\.ssh\sshepherd-test-ld.pub"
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

Go on to [04. Unlock Is Unsupported](04-unlock-is-unsupported.md).
