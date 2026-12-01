# 03. An Unknown Command Is Named

## Purpose

This test checks that a command sshepherd does not have gets clap's usage
message naming it, on standard error. It passes when the message names the
unknown command, and disappears with standard error hidden.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- An ordinary console. No elevated rights are needed.

## Setup

This test runs no command that changes anything, so there is nothing to
record.

## Procedure

### 1. Run a command that does not exist

```powershell shell-windows
sshepherd frobnicate
```

> [!NOTE]
>
> Argument errors are clap's own messages: the only errors that run to several
> lines and have no code location in brackets.

```text expected-result
error: unrecognized subcommand 'frobnicate'

Usage: sshepherd.exe [OPTIONS] <COMMAND>

For more information, try '--help'.
```

### 2. Check the message is on standard error

```powershell shell-windows
sshepherd frobnicate 2>$null
```

> [!EXPECTED]
>
> Nothing shows, because the whole message is on standard error.

## Cleanup

### C1. Nothing to restore

Setup recorded nothing, so there is nothing to restore.

### C2. Next

Go on to [04. A Missing Argument Is Named](04-missing-argument-is-named.md).
