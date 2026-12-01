# 04. Unlock Is Unsupported

> [!CAUTION]
>
> **Step 2 can't pass yet.** The
> [`keys unlock` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-unlock)
> puts the prompt on standard error, but today sshepherd writes it straight to
> the console, so hiding standard error does not hide it. Run step 2 anyway
> and note it as failed, because the prompt still shows, but check that the
> error line disappears, which shows the error is on standard error.

## Purpose

This test checks that `sshepherd keys unlock`, on the Windows agent, asks once
for the passphrase without showing it, then refuses plainly with
`the SSH agent doesn't support locking`, because the Windows agent hangs up
when asked to unlock. It passes when the prompt and the error match, and the
prompt and the error are on standard error.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [01. Lock Is Unsupported](01-lock-is-unsupported.md) has passed, apart from its
  step 2, which can't pass yet, so the agent is known not to be locked.

## Setup

Asking an unlocked agent to unlock changes nothing, so there is nothing to
record.

## Procedure

### 1. Unlock the agent

Type `sshepherd-test` at the prompt, here and in step 2. What
you type does not show. There is one prompt only.

```powershell shell-windows
sshepherd keys unlock
```

> [!NOTE]
>
> The last line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code. The
> prompt ends with a space and waits on the same line.

```text expected-result __reconstructed__
Passphrase to unlock the SSH agent: 
the SSH agent doesn't support locking
```

### 2. Check the prompt and the error are on standard error

Run the command again with standard error hidden, and type `sshepherd-test`
at the prompt.

> [!CAUTION]
>
> **This step can't pass yet.** The
> [`keys unlock` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-unlock)
> puts the prompt on standard error, and the error goes there too, so with
> standard error hidden nothing should be printed. Today the `rpassword`
> library sshepherd uses writes its prompt straight to the console, so the
> prompt still shows and only the error line disappears. Run this step anyway
> and note it as failed, but check that the error line disappears, which shows
> the error is on standard error.

```powershell shell-windows
sshepherd keys unlock 2>$null
```

> [!NOTE]
>
> The box shows what sshepherd prints today, not what the definition wants,
> which is nothing at all.

```text expected-result __reconstructed__
Passphrase to unlock the SSH agent: 
```

## Cleanup

### C1. Nothing to restore

Setup recorded nothing, so there is nothing to restore.

### C2. Next

Go on to [05. Lock And Unlock Refuse Without A Terminal](05-lock-and-unlock-refuse-without-a-terminal.md).
