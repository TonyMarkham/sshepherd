# 01. Commands Refuse A Stopped Agent

> [!PURPOSE]
>
> Every key command that needs a running agent checks it first, and refuses a stopped agent before doing anything else, with the error that names `sshepherd start`.

> [!SETUP]
>
> [S50. Stopped Agent And Free Name D](../common/setup/S50-stopped-agent-and-free-name-d.md)

### 1. Add the standard keys

> [!WHY]
>
> This checks `keys add` refuses before running `ssh-add`.

> [!NOTE]
>
> `keys list`, which still lists with a stopped agent, is checked in [04. List Keys With A Stopped Agent](../06-list-keys/04-list-keys-with-a-stopped-agent.md).

```powershell shell-windows
sshepherd keys add
```

> [!NOTE]
>
> The error line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.
>
> `ssh-add` does not run, and nothing asks for a passphrase.

```text expected-result
the SSH agent is stopped; run `sshepherd start` first [crates\cli\src\commands\keys_command.rs:538:53]
```

### 2. Remove every key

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
the SSH agent is stopped; run `sshepherd start` first [crates\cli\src\commands\keys_command.rs:538:53]
```

### 3. Lock the agent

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
the SSH agent is stopped; run `sshepherd start` first [crates\cli\src\commands\keys_command.rs:538:53]
```

### 4. Unlock the agent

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
the SSH agent is stopped; run `sshepherd start` first [crates\cli\src\commands\keys_command.rs:538:53]
```

### 5. Make and add a new key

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
the SSH agent is stopped; run `sshepherd start` first [crates\cli\src\commands\keys_command.rs:538:53]
```

### 6. Check that add-new made nothing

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

> [!TEARDOWN]
>
> [T45. Stopped Agent And Free Name D](../common/teardown/T45-stopped-agent-and-free-name-d.md)

> [!NEXT]
>
> [02. Commands Refuse A Disabled Agent](02-commands-refuse-a-disabled-agent.md)
