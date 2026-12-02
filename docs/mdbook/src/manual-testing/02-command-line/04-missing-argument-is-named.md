# 04. A Missing Argument Is Named

> [!PURPOSE]
>
> A command run without an argument it needs, here `autostart` without `on` or `off`, gets clap's usage message naming the missing argument, on standard error.

> [!SETUP]
>
> [S01. Alias](../common/setup/S01-alias.md)

### 1. Run autostart without on or off

> [!WHY]
>
> This checks that the message names the missing `<STATE>` argument.

```powershell shell-windows
sshepherd autostart
```

> [!NOTE]
>
> Argument errors are clap's own messages: the only errors that run to several lines and have no code location in brackets.

```text expected-result
error: the following required arguments were not provided:
  <STATE>

Usage: sshepherd.exe autostart <STATE>

For more information, try '--help'.
```

### 2. Check the message is on standard error

> [!WHY]
>
> This checks that the whole message is written to standard error, so hiding it leaves nothing.

```powershell shell-windows
sshepherd autostart 2>$null
```

```text expected-result
```

### 3. Confirm the startup type is unchanged

> [!WHY]
>
> This checks that clap refused the command before `autostart` changed anything.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> The output below is the state [01. Windows SSH Agent](../00-before-you-start/01-windows-ssh-agent.md) sets up, so `autostart` changed nothing.

```text expected-result

 Status StartType
 ------ ---------
Running Automatic

```

> [!TEARDOWN]
>
> No teardown is needed.

> [!NEXT]
>
> [03. Start And Stop](../03-start-and-stop/README.md)
