# 03. An Unknown Command Is Named

> [!PURPOSE]
>
> A command sshepherd does not have gets clap's usage message naming it, on standard error.

> [!SETUP]
>
> [S01. Alias](../common/setup/S01-alias.md)

### 1. Run a command that does not exist

> [!WHY]
>
> This checks that the message names the unknown command.

```powershell shell-windows
sshepherd frobnicate
```

> [!NOTE]
>
> Argument errors are clap's own messages: the only errors that run to several lines and have no code location in brackets.

```text expected-result
error: unrecognized subcommand 'frobnicate'

Usage: sshepherd.exe [OPTIONS] <COMMAND>

For more information, try '--help'.
```

### 2. Check the message is on standard error

> [!WHY]
>
> This checks that the whole message is written to standard error, so hiding it leaves nothing.

```powershell shell-windows
sshepherd frobnicate 2>$null
```

```text expected-result
```

> [!TEARDOWN]
>
> No teardown is needed.

> [!NEXT]
>
> [04. A Missing Argument Is Named](04-missing-argument-is-named.md)
