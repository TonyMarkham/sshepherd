# 01. Lock Is Unsupported

> [!PURPOSE]
>
> `sshepherd keys lock`, on the Windows agent, asks for a new passphrase twice without showing it, then refuses plainly with `the SSH agent doesn't support locking`, because the Windows agent hangs up when asked to lock.

> [!CAUTION]
>
> **Step 2 can't pass yet.**
>
> The [`keys lock` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-lock) puts the prompts on standard error, but today sshepherd writes them straight to the console, so hiding standard error does not hide them.
>
> Run step 2 anyway and note it as failed, because the prompts still show, but check that the error line disappears, which shows the error is on standard error.

> [!SETUP]
>
> [S47. Recorded Agent Keys And Added Key LU](../common/setup/S47-recorded-agent-keys-and-added-key-lu.md)

### 1. Lock the agent

> [!WHY]
>
> This checks the prompts and the error `keys lock` gives.

> [!NOTE]
>
> This test uses one passphrase throughout: `sshepherd-test`.
>
> Type it at both prompts here, at both in step 2, at both of `ssh-add`'s prompts in step 3, and at the prompt in the teardown if you run its unlock command.
>
> What you type does not show.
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
the SSH agent doesn't support locking
```

### 2. Check the prompts and the error are on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so only what is not on it shows.

> [!NOTE]
>
> Type `sshepherd-test` at both prompts.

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

### 3. Confirm the refusal comes from the agent

> [!WHY]
>
> Windows' own `ssh-add` fails to lock the agent too.

> [!NOTE]
>
> Type `sshepherd-test` at both of its prompts; what you type does not show.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -x
```

> [!NOTE]
>
> The reason after `Failed to lock agent: ` comes from OpenSSH's own code, not sshepherd's, and may be worded differently in your version of Windows' OpenSSH.
>
> What matters is that the last line starts `Failed to lock agent`, and that there is no `Agent locked.` line.

```text expected-result __unverified__
Enter lock password: 
Again: 
Failed to lock agent: communication with agent failed
```

### 4. Confirm the agent still lists its keys

> [!WHY]
>
> A locked agent would list no keys at all.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The lines step 2 of the setup recorded, plus one ending `sshepherd test lu (ED25519)`.
>
> If the setup recorded `The agent has no identities.`, the test key's line is the only output.

### 5. Confirm the agent still reports as running

> [!WHY]
>
> This checks sshepherd still finds the agent running and used by `ssh`.

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> If another SSH agent is running, such as Pageant, an `also found:` line for it comes between these two lines.

```text expected-result __unverified__
running (automatic) at \\.\pipe\openssh-ssh-agent
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

> [!TEARDOWN]
>
> [T42. Recorded Agent Keys And Added Key LU](../common/teardown/T42-recorded-agent-keys-and-added-key-lu.md)

> [!NEXT]
>
> [02. Lock Refuses An Empty Passphrase](02-lock-refuses-an-empty-passphrase.md)
