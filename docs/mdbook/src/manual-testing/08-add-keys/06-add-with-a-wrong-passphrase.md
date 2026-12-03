# 06. Add With A Wrong Passphrase

> [!PURPOSE]
>
> When `ssh-add` cannot add a key because its passphrase is wrong, `sshepherd keys add` shows `ssh-add`'s own message, then an error that gives the command to try again, and the command it gives adds the key once the right passphrase is typed.

> [!SETUP]
>
> [S27. Recorded Agent Keys And Key W With A Passphrase](../common/setup/S27-recorded-agent-keys-and-key-w-with-a-passphrase.md)

### 1. Add the key, and type a wrong passphrase

> [!WHY]
>
> This makes `ssh-add` fail on a wrong passphrase.

> [!NOTE]
>
> Run this in your test console, which you type into: `ssh-add` asks for the passphrase there.
>
> When `ssh-add` asks for the passphrase for `sshepherd-test-w` in your `.ssh` folder, type `wrong` and press Enter; what you type is not shown.
>
> `ssh-add` then asks again, and waits: leave that second prompt for step 2.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-w"
```

```text expected-result
Enter passphrase for C:\Users\tony\.ssh\sshepherd-test-w:
Bad passphrase, try again for C:\Users\tony\.ssh\sshepherd-test-w:
```

### 2. Give up at the second prompt

> [!WHY]
>
> This checks the error sshepherd gives when `ssh-add` fails.

> [!NOTE]
>
> At `ssh-add`'s second prompt, press Enter without typing anything.

```text expected-result
ssh-add stopped with exit code: 1; its message above says why, and `sshepherd keys add C:\Users\tony\.ssh\sshepherd-test-w` tries again [crates\cli\src\commands\keys_command.rs:246:17]
```

### 3. Confirm with Windows that the key was not added

> [!WHY]
>
> This checks the failed add left the agent alone.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result
The agent has no identities.
```

### 4. Run the command the error gave, with the right passphrase

> [!WHY]
>
> This checks the command the error gave adds the key.

> [!NOTE]
>
> When `ssh-add` asks for the passphrase, type `sshepherd-test-passphrase` and press Enter.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-w"
```

```text expected-result
Enter passphrase for C:\Users\tony\.ssh\sshepherd-test-w:
Identity added: C:\Users\tony\.ssh\sshepherd-test-w (sshepherd test w)
added SHA256:JurB6aG+CHZivMFuvhkusmHH7K6d/1t/XI1XmYKgZw8 sshepherd test w (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it
```

> [!TEARDOWN]
>
> [T24. Recorded Agent Keys And Key W With A Passphrase](../common/teardown/T24-recorded-agent-keys-and-key-w-with-a-passphrase.md)

> [!NEXT]
>
> [07. Add A Missing Key File](07-add-a-missing-key-file.md)
