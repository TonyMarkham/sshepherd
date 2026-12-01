# 02. Keep A Key That Was Not Added

> [!CAUTION]
>
> **Step 2 can't pass yet.** The rules for every feature in PLAN.md allow an
> error one code location, at its end. Today the reason inside this error is
> sshepherd's own `ssh-add` error, with its own code location, so the line has
> two: one in the middle and one at the end. Do step 2 anyway, because it ends
> the `keys add-new` that step 1 starts, and the steps after it need that. Its
> box shows what sshepherd prints today, so record step 2 as failed even when
> your output matches the box.

## Purpose

This test checks that when `sshepherd keys add-new` makes a key but `ssh-add`
fails to add it, the key stays on disk, and the error says it was made but not
added, gives the reason, gives the `sshepherd keys add` command that adds it,
and ends with one code location. It passes when the error is worded that way,
both key files exist, and the agent does not hold the key.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [06. Add With A Wrong Passphrase](../08-add-keys/06-add-with-a-wrong-passphrase.md)
  has passed: this test shows its error inside its own.
- An ordinary console with a keyboard: you type the passphrase. No elevated
  rights are needed.

## Setup

### S1. Record the keys the agent holds

Record the keys the agent holds now, so step 3 and Cleanup can be checked
against them. Keep this output.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints one line for each key the agent holds, or
> `The agent has no identities.`

### S2. Check the test key does not exist

Check that the test key `sshepherd-test-c` does not exist yet.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-c", "$HOME\.ssh\sshepherd-test-c.pub"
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

### 1. Make a key, and give its passphrase to ssh-keygen

When `ssh-keygen` asks for a passphrase, type `sshepherd-test-passphrase` and
press Enter, then type it again when it asks to confirm. What you type is not
shown.

Then `ssh-add` asks for the passphrase for `sshepherd-test-c` in your `.ssh`
folder. Do not type anything there, and do not press Enter yet: answering it spoils the test. Step 2 says what to do at
that prompt.

Note the fingerprint `ssh-keygen` prints after `The key fingerprint is:`:
steps 3 and 4 look for it.

```powershell shell-windows
sshepherd keys add-new sshepherd-test-c
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`, and your fingerprint in
> place of the one below. With no `--comment`, the comment is `ssh-keygen`'s
> default, expected to be your user and computer name: it shows in place of
> `tester@TESTPC`.

```text expected-result __reconstructed__
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tester\.ssh\sshepherd-test-c
Your public key has been saved in C:\Users\tester\.ssh\sshepherd-test-c.pub
The key fingerprint is:
SHA256:Nx4pTe7kWa1rYc6vQm9sLb2hJu5dGo0iZf3nRk8tVwc tester@TESTPC
The key's randomart image is:
```

> [!NOTE]
>
> After the lines above, `ssh-keygen` prints an 11-line randomart picture,
> which is different for every key and which the boxes leave out. The lines
> below are the rest of the exchange.

```text expected-result __reconstructed__
created SHA256:Nx4pTe7kWa1rYc6vQm9sLb2hJu5dGo0iZf3nRk8tVwc tester@TESTPC (ssh-ed25519)
  private key, keep it secret: C:\Users\tester\.ssh\sshepherd-test-c
  public key, give it to servers and sites such as GitHub: C:\Users\tester\.ssh\sshepherd-test-c.pub
  next: run `sshepherd keys add C:\Users\tester\.ssh\sshepherd-test-c`
Enter passphrase for C:\Users\tester\.ssh\sshepherd-test-c:
```

### 2. Give up when ssh-add asks

> [!CAUTION]
>
> This step can't pass yet. To pass, its error would end with exactly one code
> location in square brackets. Today the line has two: one in the middle, after
> `tries again`, from the `ssh-add` error inside it, and one at the end. Do it
> anyway: steps 3 and 4 need `keys add-new` to have ended.

At `ssh-add`'s prompt for `sshepherd-test-c`, press Enter without typing
anything.

> [!NOTE]
>
> The box shows what sshepherd prints today, not what the definition requires.
> Your home folder shows in place of `C:\Users\tester`. The code location in
> the middle of the line is shown as it was worked out from today's source:
> its line and column change with the code, so yours may show other numbers
> there. The line ends with one code location in square brackets, which the
> box leaves out because its file, line and column change with the code. The
> line is on standard error.

```text expected-result __reconstructed__
the new key at C:\Users\tester\.ssh\sshepherd-test-c was made but not added to the SSH agent: ssh-add stopped with exit code: 1; its message above says why, and `sshepherd keys add C:\Users\tester\.ssh\sshepherd-test-c` tries again [crates\cli\src\commands\keys_command.rs:246:17]; `sshepherd keys add C:\Users\tester\.ssh\sshepherd-test-c` adds it
```

### 3. Check the key stayed on disk and is not in the agent

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-c", "$HOME\.ssh\sshepherd-test-c.pub"
```

```text expected-result __reconstructed__
True
True
```

Then check the agent does not hold the key.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints the same lines Setup recorded, with no line for the fingerprint
> you noted in step 1.

### 4. Add the key with the command the error gave

When `ssh-add` asks for the passphrase, type `sshepherd-test-passphrase` and
press Enter.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-c"
```

> [!NOTE]
>
> Your home folder, the default comment and the fingerprint you noted in step 1
> show in place of the ones below.

```text expected-result __reconstructed__
Enter passphrase for C:\Users\tester\.ssh\sshepherd-test-c:
Identity added: C:\Users\tester\.ssh\sshepherd-test-c (tester@TESTPC)
added SHA256:Nx4pTe7kWa1rYc6vQm9sLb2hJu5dGo0iZf3nRk8tVwc tester@TESTPC (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it
```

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
    $key = "$HOME\.ssh\sshepherd-test-c"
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
Test-Path "$HOME\.ssh\sshepherd-test-c", "$HOME\.ssh\sshepherd-test-c.pub"
```

```text expected-result __reconstructed__
False
False
```

### C5. Next

Go on to [03. Add New Refuses Without A Terminal](03-add-new-refuses-without-a-terminal.md).
