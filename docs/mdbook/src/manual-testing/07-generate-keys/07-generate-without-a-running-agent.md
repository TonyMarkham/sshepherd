# 07. Generate Without A Running Agent

> [!PURPOSE]
>
> `sshepherd keys generate` makes a key while the agent is stopped, because making a key does not need the agent, and leaves the agent stopped.

> [!SETUP]
>
> [S18. Stopped Agent And Free Name S](../common/setup/S18-stopped-agent-and-free-name-s.md)

### 1. Check the agent is stopped

> [!WHY]
>
> The test needs the agent stopped before the key is made.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status
```

```text expected-result
 Status
 ------
Stopped
```

### 2. Generate a key

> [!WHY]
>
> This checks that `keys generate` makes a key without the agent.

> [!NOTE]
>
> Run this in your test console, which you type into: `ssh-keygen` asks for the new key's passphrase there.
>
> Press Enter without typing at both of `ssh-keygen`'s passphrase prompts, so the key has no passphrase.

```powershell shell-windows
sshepherd keys generate sshepherd-test-s --comment "sshepherd test s"
```

> [!NOTE]
>
> No error about the agent appears.

```text expected-result
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tony\.ssh\sshepherd-test-s
Your public key has been saved in C:\Users\tony\.ssh\sshepherd-test-s.pub
The key fingerprint is:
SHA256:uoB/vH23L8ZZXCZmRBMnnUvNLh49kbcZNh4OJfk3BX4 sshepherd test s
The key's randomart image is:
+--[ED25519 256]--+
|             oO*=|
|             +o&*|
|             .OoE|
|              *@*|
|        S    = *+|
|   .   .      +  |
|  . ...    . o   |
|   . .oo  . *    |
|    ..o... o.+.  |
+----[SHA256]-----+
created SHA256:uoB/vH23L8ZZXCZmRBMnnUvNLh49kbcZNh4OJfk3BX4 sshepherd test s (ssh-ed25519)
  private key, keep it secret: C:\Users\tony\.ssh\sshepherd-test-s
  public key, give it to servers and sites such as GitHub: C:\Users\tony\.ssh\sshepherd-test-s.pub
  next: run `sshepherd keys add C:\Users\tony\.ssh\sshepherd-test-s`
```

### 3. Check both key files exist

> [!WHY]
>
> This checks the key was made.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-s", "$HOME\.ssh\sshepherd-test-s.pub"
```

```text expected-result
True
True
```

### 4. Confirm with Windows that the agent is still stopped

> [!WHY]
>
> This checks that making the key did not start the agent.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status
```

```text expected-result
 Status
 ------
Stopped
```

> [!TEARDOWN]
>
> [T15. Stopped Agent And Free Name S](../common/teardown/T15-stopped-agent-and-free-name-s.md)

> [!NEXT]
>
> [08. Refuse An Existing Key File](08-refuse-an-existing-key-file.md)
