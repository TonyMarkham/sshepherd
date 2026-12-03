# 02. Commands Refuse A Disabled Agent

> [!PURPOSE]
>
> A stopped, disabled agent is refused by every command that needs a usable agent, with the error that names `sshepherd enable --elevate`.

> [!SETUP]
>
> [S51. Disabled Stopped Agent And Free Name D](../common/setup/S51-disabled-stopped-agent-and-free-name-d.md)

### 1. Start the agent

> [!WHY]
>
> This checks `start` refuses a disabled agent rather than changing the service.

> [!NOTE]
>
> What `status` reports for this agent is checked in [02. Report A Disabled Agent](../04-enable-and-disable/02-report-a-disabled-agent.md), and `keys list`, which still lists, in [05. List Keys With A Disabled Agent](../06-list-keys/05-list-keys-with-a-disabled-agent.md).

```powershell shell-windows
sshepherd start
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.

```text expected-result
the SSH agent is disabled; run `sshepherd enable --elevate` first [crates\cli\src\commands\command.rs:286:20]
```

### 2. Turn autostart on

> [!WHY]
>
> This checks `autostart on` refuses before doing anything.

```powershell shell-windows
sshepherd autostart on
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.

```text expected-result
the SSH agent is disabled; run `sshepherd enable --elevate` first [crates\cli\src\commands\command.rs:357:20]
```

### 3. Add the standard keys

> [!WHY]
>
> This checks `keys add` refuses before doing anything.

```powershell shell-windows
sshepherd keys add
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.
>
> `ssh-add` does not run, and nothing asks for a passphrase.

```text expected-result
the SSH agent is disabled; run `sshepherd enable --elevate` first [crates\cli\src\commands\keys_command.rs:537:18]
```

### 4. Remove every key

> [!WHY]
>
> This checks `keys remove --all` refuses before doing anything.

```powershell shell-windows
sshepherd keys remove --all
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.

```text expected-result
the SSH agent is disabled; run `sshepherd enable --elevate` first [crates\cli\src\commands\keys_command.rs:537:18]
```

### 5. Lock the agent

> [!WHY]
>
> This checks `keys lock` refuses before doing anything.

```powershell shell-windows
sshepherd keys lock
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.
>
> No passphrase prompt appears before the error.

```text expected-result
the SSH agent is disabled; run `sshepherd enable --elevate` first [crates\cli\src\commands\keys_command.rs:537:18]
```

### 6. Unlock the agent

> [!WHY]
>
> This checks `keys unlock` refuses before doing anything.

```powershell shell-windows
sshepherd keys unlock
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.
>
> No passphrase prompt appears before the error.

```text expected-result
the SSH agent is disabled; run `sshepherd enable --elevate` first [crates\cli\src\commands\keys_command.rs:537:18]
```

### 7. Make and add a new key

> [!WHY]
>
> This checks `keys add-new sshepherd-test-d` refuses before doing anything.

```powershell shell-windows
sshepherd keys add-new sshepherd-test-d
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.
>
> `ssh-keygen` does not run, and nothing asks for a passphrase.

```text expected-result
the SSH agent is disabled; run `sshepherd enable --elevate` first [crates\cli\src\commands\keys_command.rs:537:18]
```

### 8. Check that add-new made nothing

> [!WHY]
>
> This checks the refusal came before any key file was made.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-d", "$HOME\.ssh\sshepherd-test-d.pub"
```

```text expected-result
False
False
```

### 9. Confirm with Windows that nothing was started or enabled

> [!WHY]
>
> This checks the agent is still in the state the setup left.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result
 Status StartType
 ------ ---------
Stopped  Disabled
```

> [!TEARDOWN]
>
> [T46. Disabled Stopped Agent And Free Name D](../common/teardown/T46-disabled-stopped-agent-and-free-name-d.md)

> [!NEXT]
>
> [13. Elevation](../13-elevation/README.md)
