# 04. A Missing Argument Is Named

## Purpose

This test checks that a command run without an argument it needs gets clap's
usage message naming the missing argument, on standard error. It uses
`autostart`, which needs `on` or `off`. It passes when the message names
`<STATE>`, disappears with standard error hidden, and the agent's startup type
is unchanged.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- An ordinary console. No elevated rights are needed.

## Setup

This test only reads state, because clap refuses the command before any of
sshepherd runs, so there is nothing to record.

## Procedure

### 1. Run autostart without on or off

```powershell shell-windows
sshepherd autostart
```

> [!NOTE]
>
> Argument errors are clap's own messages: the only errors that run to several
> lines and have no code location in brackets.

```text expected-result
error: the following required arguments were not provided:
  <STATE>

Usage: sshepherd.exe autostart <STATE>

For more information, try '--help'.
```

### 2. Check the message is on standard error

```powershell shell-windows
sshepherd autostart 2>$null
```

> [!EXPECTED]
>
> Nothing shows, because the whole message is on standard error.

### 3. Confirm the startup type is unchanged

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> The output below is the state
> [Before You Start](../README.md#before-you-start) requires, so `autostart`
> changed nothing.

```text expected-result

 Status StartType
 ------ ---------
Running Automatic

```

## Cleanup

### C1. Nothing to restore

Setup recorded nothing, so there is nothing to restore.

### C2. Next

Go on to [03. Start And Stop](../03-start-and-stop/README.md).
