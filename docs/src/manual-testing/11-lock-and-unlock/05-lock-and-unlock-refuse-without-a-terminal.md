# 05. Lock And Unlock Refuse Without A Terminal

## Purpose

This test checks that `sshepherd keys lock` and `sshepherd keys unlock` refuse
at once when standard input is not a terminal, naming the command, rather than
showing a prompt that would wait forever. Piping in empty input stands in for
nobody being at the keyboard. It passes when each command prints its
no-terminal error without a prompt.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).

## Setup

Both commands refuse before asking for anything or sending anything to the
agent, so this test changes nothing and there is nothing to record.

## Procedure

### 1. Lock with no terminal

```powershell shell-windows
"" | sshepherd keys lock
```

> [!NOTE]
>
> The line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code. The
> command returns at once, with no `Passphrase to lock the SSH agent:` prompt.

```text expected-result __reconstructed__
keys lock needs a terminal to ask for a passphrase
```

### 2. Unlock with no terminal

```powershell shell-windows
"" | sshepherd keys unlock
```

> [!NOTE]
>
> The line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code. The
> command returns at once, with no `Passphrase to unlock the SSH agent:`
> prompt.

```text expected-result __reconstructed__
keys unlock needs a terminal to ask for a passphrase
```

## Cleanup

### C1. Nothing to restore

Setup recorded nothing, so there is nothing to restore.

### C2. Next

Go on to [12. Refusals](../12-refusals/README.md).
