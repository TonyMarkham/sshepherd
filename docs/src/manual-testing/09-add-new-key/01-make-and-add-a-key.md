# 01. Make And Add A Key

## Purpose

This test checks that `sshepherd keys add-new` makes a new key pair with
Windows' own `ssh-keygen`, which asks for the passphrase twice, prints what
`keys generate` prints, then adds the key with Windows' own `ssh-add`, which
asks for the passphrase once more, and prints what `keys add` prints. It
passes when both sets of messages show in that order, both key files exist,
and Windows' `ssh-add -l` shows the agent holding the new key.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console with a keyboard: you type the passphrase three times. No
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

### S2. Check the test key does not exist

Check that the test key `sshepherd-test-b` does not exist yet.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-b", "$HOME\.ssh\sshepherd-test-b.pub"
```

> [!WARNING]
>
> If either line prints `True`, a file is left from an earlier run: run this
> test's Cleanup, then start this Setup again.

```text expected-result __reconstructed__
False
False
```

## Procedure

### 1. Make and add a key with a passphrase

When `ssh-keygen` asks for a passphrase, type `sshepherd-test-passphrase` and
press Enter, then type it again when it asks to confirm. When `ssh-add` then
asks for the passphrase for `sshepherd-test-b` in your `.ssh` folder, type it a
third time. What you type at the three prompts is never shown.

Note the fingerprint `ssh-keygen` prints after `The key fingerprint is:`:
steps 3 and 4 look for it.

```powershell shell-windows
sshepherd keys add-new sshepherd-test-b --comment "sshepherd test b"
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`. The fingerprint after
> `SHA256:` is different for every new key: yours shows in place of the one
> below.

```text expected-result __reconstructed__
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tester\.ssh\sshepherd-test-b
Your public key has been saved in C:\Users\tester\.ssh\sshepherd-test-b.pub
The key fingerprint is:
SHA256:Wf2kRn6tYb9qLe3vXa0mHc5sJd8uPg1iZo4nTk7hMbQ sshepherd test b
The key's randomart image is:
```

> [!NOTE]
>
> After the lines above, `ssh-keygen` prints an 11-line randomart picture,
> which is different for every key and which the boxes leave out. The lines
> below are the rest of the exchange.
>
> The fingerprint is the same on the `created` and `added` lines below: yours
> shows in place of the one below.

```text expected-result __reconstructed__
created SHA256:Wf2kRn6tYb9qLe3vXa0mHc5sJd8uPg1iZo4nTk7hMbQ sshepherd test b (ssh-ed25519)
  private key, keep it secret: C:\Users\tester\.ssh\sshepherd-test-b
  public key, give it to servers and sites such as GitHub: C:\Users\tester\.ssh\sshepherd-test-b.pub
  next: run `sshepherd keys add C:\Users\tester\.ssh\sshepherd-test-b`
Enter passphrase for C:\Users\tester\.ssh\sshepherd-test-b:
Identity added: C:\Users\tester\.ssh\sshepherd-test-b (sshepherd test b)
added SHA256:Wf2kRn6tYb9qLe3vXa0mHc5sJd8uPg1iZo4nTk7hMbQ sshepherd test b (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it
```

### 2. Check both key files exist

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-b", "$HOME\.ssh\sshepherd-test-b.pub"
```

```text expected-result __reconstructed__
True
True
```

### 3. Confirm with Windows that the public key file holds the new key

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-b.pub"
```

> [!NOTE]
>
> Your fingerprint, the one you noted in step 1, shows in place of the one
> below.

```text expected-result __reconstructed__
256 SHA256:Wf2kRn6tYb9qLe3vXa0mHc5sJd8uPg1iZo4nTk7hMbQ sshepherd test b (ED25519)
```

### 4. Confirm with Windows that the agent holds the new key

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints every key line Setup recorded, plus one more line, the same line
> step 3 printed: `256`, the fingerprint you noted in step 1, then
> `sshepherd test b (ED25519)`. If Setup recorded
> `The agent has no identities.`, that new line is the only output.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the test key

Take the test key out of the agent, then delete its files. Setup checked that
neither file existed before the test. If the agent does not hold the key,
`ssh-add` says it could not remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-b"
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

### C2. Start the agent if C1 found it stopped

Only if C1 stopped because the agent is not running, start the agent, then run
C1 again.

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
Test-Path "$HOME\.ssh\sshepherd-test-b", "$HOME\.ssh\sshepherd-test-b.pub"
```

```text expected-result __reconstructed__
False
False
```

### C5. Next

Go on to [02. Keep A Key That Was Not Added](02-keep-a-key-that-was-not-added.md).
