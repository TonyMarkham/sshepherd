# 02. Keep A Key That Was Not Added

> [!PURPOSE]
>
> When `sshepherd keys add-new` makes a key but `ssh-add` fails to add it, the key stays on disk, and the error says it was made but not added, gives the reason, gives the `sshepherd keys add` command that adds it, and ends with one code location.

> [!CAUTION]
>
> **Step 2 can't pass yet.**
>
> The rules for every feature in PLAN.md allow an error one code location, at its end.
>
> Today the reason inside this error is sshepherd's own `ssh-add` error, with its own code location, so the line has two: one in the middle and one at the end.
>
> Do step 2 anyway, because it ends the `keys add-new` that step 1 starts, and the steps after it need that.
>
> Its box shows what sshepherd prints today, so record step 2 as failed even when your output matches the box.

> [!SETUP]
>
> [S36. Recorded Agent Keys And Free Name C](../common/setup/S36-recorded-agent-keys-and-free-name-c.md)

### 1. Make a key, and give its passphrase to ssh-keygen

> [!WHY]
>
> This makes the key, and leaves `ssh-add`'s prompt for step 2 to fail.

> [!NOTE]
>
> Run this in your test console, which you type into.
>
> When `ssh-keygen` asks for a passphrase, type `sshepherd-test-passphrase` and press Enter, then type it again when it asks to confirm; what you type is not shown.

> [!WARNING]
>
> Then `ssh-add` asks for the passphrase for `sshepherd-test-c` in your `.ssh` folder: do not type anything there, and do not press Enter yet, because answering it spoils the test.
>
> Step 2 says what to do at that prompt.

```powershell shell-windows
sshepherd keys add-new sshepherd-test-c
```

> [!NOTE]
>
> With no `--comment`, the comment is `ssh-keygen`'s default, expected to be your user and computer name.

```text expected-result __unverified__
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tony\.ssh\sshepherd-test-c
Your public key has been saved in C:\Users\tony\.ssh\sshepherd-test-c.pub
The key fingerprint is:
SHA256:7Tn2kWqZ0bYcR5vLm8sJd3hXf1gPu6eAo9iKy4wNtBs tony@DESKTOP-NEW
The key's randomart image is:
+--[ED25519 256]--+
|  .o.            |
| . +.o           |
|. = * .          |
| + B = .         |
|o B * = S        |
|.=.B.+ +         |
|o.*=E.o          |
|.o=*o+           |
|.o+=+.           |
+----[SHA256]-----+
created SHA256:7Tn2kWqZ0bYcR5vLm8sJd3hXf1gPu6eAo9iKy4wNtBs tony@DESKTOP-NEW (ssh-ed25519)
  private key, keep it secret: C:\Users\tony\.ssh\sshepherd-test-c
  public key, give it to servers and sites such as GitHub: C:\Users\tony\.ssh\sshepherd-test-c.pub
  next: run `sshepherd keys add C:\Users\tony\.ssh\sshepherd-test-c`
Enter passphrase for C:\Users\tony\.ssh\sshepherd-test-c:
```

### 2. Give up when ssh-add asks

> [!WHY]
>
> This checks the error `keys add-new` gives when adding fails.

> [!CAUTION]
>
> This step can't pass yet.
>
> To pass, its error would end with exactly one code location in square brackets.
>
> Today the line has two: one in the middle, after `tries again`, from the `ssh-add` error inside it, and one at the end.
>
> Do it anyway: steps 3 and 4 need `keys add-new` to have ended.

> [!NOTE]
>
> At `ssh-add`'s prompt for `sshepherd-test-c`, press Enter without typing anything.
>
> This is what sshepherd prints today, not what the definition requires.

```text expected-result __unverified__
the new key at C:\Users\tony\.ssh\sshepherd-test-c was made but not added to the SSH agent: ssh-add stopped with exit code: 1; its message above says why, and `sshepherd keys add C:\Users\tony\.ssh\sshepherd-test-c` tries again [crates\cli\src\commands\keys_command.rs:246:17]; `sshepherd keys add C:\Users\tony\.ssh\sshepherd-test-c` adds it [crates\cli\src\commands\keys_command.rs:372:27]
```

### 3. Check the key stayed on disk

> [!WHY]
>
> A key that could not be added must not be lost.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-c", "$HOME\.ssh\sshepherd-test-c.pub"
```

```text expected-result __unverified__
True
True
```

### 4. Check the agent does not hold the key

> [!WHY]
>
> This checks the failed add left the agent alone.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result __unverified__
The agent has no identities.
```

### 5. Add the key with the command the error gave

> [!WHY]
>
> This checks the command in the error adds the key.

> [!NOTE]
>
> When `ssh-add` asks for the passphrase, type `sshepherd-test-passphrase` and press Enter.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-c"
```

```text expected-result __unverified__
Enter passphrase for C:\Users\tony\.ssh\sshepherd-test-c:
Identity added: C:\Users\tony\.ssh\sshepherd-test-c (tony@DESKTOP-NEW)
added SHA256:7Tn2kWqZ0bYcR5vLm8sJd3hXf1gPu6eAo9iKy4wNtBs tony@DESKTOP-NEW (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it
```

> [!TEARDOWN]
>
> [T31. Recorded Agent Keys And Free Name C](../common/teardown/T31-recorded-agent-keys-and-free-name-c.md)

> [!NEXT]
>
> [03. Add New Refuses Without A Terminal](03-add-new-refuses-without-a-terminal.md)
