# 05. Autostart Refuses A Disabled Agent

> [!PURPOSE]
>
> `sshepherd autostart on` and `sshepherd autostart off` refuse a disabled agent with the error that names `sshepherd enable --elevate`, and do not enable it themselves.

> [!SETUP]
>
> [S05. Disabled Agent](../common/setup/S05-disabled-agent.md)

### 1. Turn autostart on

> [!WHY]
>
> This checks that `autostart on` refuses a disabled agent and names the command that enables it.

```powershell shell-windows
sshepherd autostart on
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.

```text expected-result
the SSH agent is disabled; run `sshepherd enable --elevate` first [crates\cli\src\commands\command.rs:357:20]
```

### 2. Turn autostart off

> [!WHY]
>
> This checks that `autostart off` refuses a disabled agent the same way.

```powershell shell-windows
sshepherd autostart off
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.

```text expected-result
the SSH agent is disabled; run `sshepherd enable --elevate` first [crates\cli\src\commands\command.rs:357:20]
```

### 3. Check the error is on standard error

> [!WHY]
>
> The error goes to standard error, so hiding it leaves nothing.

```powershell shell-windows
sshepherd autostart on 2>$null
```

```text expected-result
```

### 4. Confirm with Windows that the agent is still disabled

> [!WHY]
>
> This checks that neither command enabled the agent.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result
 Status StartType
 ------ ---------
Running  Disabled
```

> [!TEARDOWN]
>
> [T03. Startup Type](../common/teardown/T03-startup-type.md)

> [!NEXT]
>
> [06. List Keys](../06-list-keys/README.md)
