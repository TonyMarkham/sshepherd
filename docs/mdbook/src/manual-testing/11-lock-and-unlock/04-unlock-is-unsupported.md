# 04. Unlock Is Unsupported

> [!PURPOSE]
>
> `sshepherd keys unlock`, on the Windows agent, asks once for the passphrase without showing it, then refuses plainly with `the SSH agent doesn't support locking`, because the Windows agent hangs up when asked to unlock.

> [!CAUTION]
>
> **Step 2 can't pass yet.**
>
> The [`keys unlock` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-unlock) puts the prompt on standard error, but today sshepherd writes it straight to the console, so hiding standard error does not hide it.
>
> Run step 2 anyway and note it as failed, because the prompt still shows, but check that the error line disappears, which shows the error is on standard error.

> [!SETUP]
>
> [Running Agent](../common/setup/running-agent.md)

### 1. Unlock the agent

> [!WHY]
>
> This checks the prompt and the error `keys unlock` gives.

> [!NOTE]
>
> Type `sshepherd-test` at the prompt, here and in step 2.
>
> What you type does not show.
>
> There is one prompt only.

```powershell shell-windows
sshepherd keys unlock
```

> [!NOTE]
>
> The last line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.
>
> The prompt ends with a space and waits on the same line.

```text expected-result __unverified__
Passphrase to unlock the SSH agent: 
the SSH agent doesn't support locking
```

### 2. Check the prompt and the error are on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so only what is not on it shows.

> [!NOTE]
>
> Type `sshepherd-test` at the prompt.

> [!CAUTION]
>
> **This step can't pass yet.**
>
> The [`keys unlock` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-unlock) puts the prompt on standard error, and the error goes there too, so with standard error hidden nothing should be printed.
>
> Today the `rpassword` library sshepherd uses writes its prompt straight to the console, so the prompt still shows and only the error line disappears.
>
> Run this step anyway and note it as failed, but check that the error line disappears, which shows the error is on standard error.

```powershell shell-windows
sshepherd keys unlock 2>$null
```

> [!NOTE]
>
> The box shows what sshepherd prints today, not what the definition wants, which is nothing at all.

```text expected-result __unverified__
Passphrase to unlock the SSH agent: 
```

> [!TEARDOWN]
>
> No teardown is needed.

> [!NEXT]
>
> [05. Lock And Unlock Refuse Without A Terminal](05-lock-and-unlock-refuse-without-a-terminal.md)
