# 01. Refuse Without Elevate

> [!PURPOSE]
>
> A command needing administrator rights, run without `--elevate` from an ordinary console, refuses with an error naming `--elevate`.

> [!SETUP]
>
> [Ordinary Console And Recorded Agent](../common/setup/ordinary-console-and-recorded-agent.md)

### 1. Run stop without elevate

> [!WHY]
>
> `stop` needs administrator rights, so it stands in for every such command.

```powershell shell-windows
sshepherd stop
```

> [!NOTE]
>
> The line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.

```text expected-result __unverified__
stop needs administrator rights; run it again with --elevate
```

### 2. Check the error is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the error should not show.

```powershell shell-windows
sshepherd stop 2>$null
```

```text expected-result __unverified__
```

### 3. Confirm with Windows that the agent is still running

> [!WHY]
>
> This checks the refused command stopped nothing.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```

> [!TEARDOWN]
>
> [Ordinary Console And Recorded Agent](../common/teardown/ordinary-console-and-recorded-agent.md)

> [!NEXT]
>
> [02. Output Appears In The Same Console](02-output-in-the-same-console.md)
