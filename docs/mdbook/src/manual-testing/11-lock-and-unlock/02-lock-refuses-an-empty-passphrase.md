# 02. Lock Refuses An Empty Passphrase

> [!PURPOSE]
>
> `sshepherd keys lock` refuses an empty passphrase, since an empty one locks out nobody, and does not lock the agent.

> [!CAUTION]
>
> **Step 2 can't pass yet.**
>
> The [`keys lock` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-lock) puts the prompts on standard error, but today sshepherd writes them straight to the console, so hiding standard error does not hide them.
>
> Run step 2 anyway and note it as failed, because the prompts still show, but check that the error line disappears, which shows the error is on standard error.

> [!SETUP]
>
> [S48. Recorded Agent Keys And Added Key LE](../common/setup/S48-recorded-agent-keys-and-added-key-le.md)

### 1. Lock with an empty passphrase

> [!WHY]
>
> This checks the prompts and the error `keys lock` gives.

> [!NOTE]
>
> This test uses an empty passphrase throughout: press Enter without typing anything at both prompts here, at both in step 2, and at the prompt in the teardown if you run its unlock command.
>
> The second prompt appears only after you press Enter at the first.

```powershell shell-windows
sshepherd keys lock
```

> [!NOTE]
>
> The last line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.
>
> Each prompt ends with a space and waits on the same line.

```text expected-result __unverified__
Passphrase to lock the SSH agent: 
Type it again: 
an empty passphrase is not allowed, so the SSH agent was not locked
```

### 2. Check the prompts and the error are on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so only what is not on it shows.

> [!NOTE]
>
> Press Enter at both prompts without typing anything.

> [!CAUTION]
>
> **This step can't pass yet.**
>
> The [`keys lock` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-lock) puts the prompts on standard error, and the error goes there too, so with standard error hidden nothing should be printed.
>
> Today the `rpassword` library sshepherd uses writes its prompts straight to the console, so both prompts still show and only the error line disappears.
>
> Run this step anyway and note it as failed, but check that the error line disappears, which shows the error is on standard error.

```powershell shell-windows
sshepherd keys lock 2>$null
```

> [!NOTE]
>
> The box shows what sshepherd prints today, not what the definition wants, which is nothing at all.

```text expected-result __unverified__
Passphrase to lock the SSH agent: 
Type it again: 
```

### 3. Confirm the agent is not locked

> [!WHY]
>
> A locked agent would list no keys at all.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The lines step 2 of the setup recorded, plus one ending `sshepherd test le (ED25519)`.
>
> If the setup recorded `The agent has no identities.`, the test key's line is the only output.

> [!TEARDOWN]
>
> [T43. Recorded Agent Keys And Added Key LE](../common/teardown/T43-recorded-agent-keys-and-added-key-le.md)

> [!NEXT]
>
> [03. Lock Refuses Differing Passphrases](03-lock-refuses-differing-passphrases.md)
