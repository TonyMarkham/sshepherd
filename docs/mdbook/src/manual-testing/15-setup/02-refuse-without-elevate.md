# 02. Refuse Without Elevate

> [!PURPOSE]
>
> `sshepherd setup` without `--elevate`, from an ordinary console, lists the changes, then refuses with an error naming `--elevate`, and changes nothing.

> [!SETUP]
>
> [S59. Recorded Service Settings And Disabled Agent](../common/setup/S59-recorded-service-settings-and-disabled-agent.md)

### 1. Run setup without elevate

> [!WHY]
>
> `setup` needs administrator rights to make its changes, and asks for them only with `--elevate`.

```powershell shell-windows
sshepherd setup
```

> [!NOTE]
>
> No UAC prompt appears.
>
> The last line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.

```text expected-result __unverified__
will change: enable the SSH agent
will change: start the SSH agent at boot
will change: let you stop the SSH agent without administrator rights
setup needs administrator rights; run it again with --elevate
```

### 2. Check the error is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so only the list should show.

```powershell shell-windows
sshepherd setup 2>$null
```

```text expected-result __unverified__
will change: enable the SSH agent
will change: start the SSH agent at boot
will change: let you stop the SSH agent without administrator rights
```

### 3. Confirm with Windows that the agent is still disabled

> [!WHY]
>
> This checks the refused command changed nothing.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running  Disabled
```

> [!TEARDOWN]
>
> [T55. Recorded Service Settings](../common/teardown/T55-recorded-service-settings.md)

> [!NEXT]
>
> [03. Make Each Change](03-make-each-change.md)
