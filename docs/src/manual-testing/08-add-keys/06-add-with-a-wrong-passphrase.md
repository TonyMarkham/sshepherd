# 06. Add With A Wrong Passphrase

## Purpose

This test checks that when `ssh-add` cannot add a key because its passphrase
is wrong, `sshepherd keys add` shows `ssh-add`'s own message, then an error
that gives the command to try again, and that the command it gives adds the
key once the right passphrase is typed. It passes when the error
matches, the key is not in the agent after the failure, and it is after the
retry.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [01. Add By Private Key File](01-add-by-private-key-file.md) has passed.
- An ordinary console with a keyboard: `ssh-add` asks for the passphrase. No
  elevated rights are needed.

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

### S2. Make the test key with a passphrase

Make the test key `sshepherd-test-w` with the passphrase
`sshepherd-test-passphrase`, using Windows' own `ssh-keygen`. This stops with
an error, and makes nothing, if a file of that name is already there. Note the
fingerprint it prints, after `SHA256:`: the steps below use it.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-w"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N 'sshepherd-test-passphrase' -C 'sshepherd test w'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> The fingerprint after `SHA256:` is different for every new key. Yours shows
> in place of `Hb3kYv7rNq0wSe5tLc9mXa2uGd6jPo1iZf4nRs8hWkU`, here and in the
> steps below.

> [!WARNING]
>
> If it stopped, run the Cleanup of the last test you ran whose Cleanup you did
> not finish, then start this Setup again.

```text expected-result __reconstructed__
256 SHA256:Hb3kYv7rNq0wSe5tLc9mXa2uGd6jPo1iZf4nRs8hWkU sshepherd test w (ED25519)
```

## Procedure

### 1. Add the key, and type a wrong passphrase

When `ssh-add` asks for the passphrase for `sshepherd-test-w` in your `.ssh`
folder, type `wrong` and press Enter. What you type is not shown. `ssh-add` then asks again, and waits: leave that second
prompt for step 2.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-w"
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`.

```text expected-result __reconstructed__
Enter passphrase for C:\Users\tester\.ssh\sshepherd-test-w:
Bad passphrase, try again for C:\Users\tester\.ssh\sshepherd-test-w:
```

### 2. Give up at the second prompt

At `ssh-add`'s second prompt, press Enter without typing anything.

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`. The line ends with one
> code location in square brackets, which the box leaves out because its file,
> line and column change with the code.
>
> The line below comes after `ssh-add`'s own prompts and messages, on standard
> error.

```text expected-result __reconstructed__
ssh-add stopped with exit code: 1; its message above says why, and `sshepherd keys add C:\Users\tester\.ssh\sshepherd-test-w` tries again
```

### 3. Confirm with Windows that the key was not added

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints the same lines Setup recorded, with no line for
> `sshepherd test w`.

### 4. Run the command the error gave, with the right passphrase

When `ssh-add` asks for the passphrase, type `sshepherd-test-passphrase` and
press Enter.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-w"
```

> [!NOTE]
>
> Your home folder and your key's fingerprint show in place of the ones below.

```text expected-result __reconstructed__
Enter passphrase for C:\Users\tester\.ssh\sshepherd-test-w:
Identity added: C:\Users\tester\.ssh\sshepherd-test-w (sshepherd test w)
added SHA256:Hb3kYv7rNq0wSe5tLc9mXa2uGd6jPo1iZf4nRs8hWkU sshepherd test w (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the test key

Take the test key out of the agent, then delete its files. Files named
`sshepherd-test-…` are only ever made by these tests. If the agent does not
hold the key, `ssh-add` says it could not remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-w"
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

### C3. Confirm the agent holds what it did before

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

### C4. Confirm the test key's files are gone

Then confirm the test key's files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-w", "$HOME\.ssh\sshepherd-test-w.pub"
```

```text expected-result __reconstructed__
False
False
```

### C5. Next

Go on to [07. Add A Missing Key File](07-add-a-missing-key-file.md).
