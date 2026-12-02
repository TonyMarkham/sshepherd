# 05. Lock And Unlock Refuse Without A Terminal

> [!PURPOSE]
>
> `sshepherd keys lock` and `sshepherd keys unlock` refuse at once when standard input is not a terminal, naming the command, rather than showing a prompt that would wait forever.

> [!SETUP]
>
> [Running Agent](../common/setup/running-agent.md)

### 1. Lock with no terminal

> [!WHY]
>
> Piping in empty input stands in for nobody being at the keyboard.

```powershell shell-windows
"" | sshepherd keys lock
```

> [!NOTE]
>
> The line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.
>
> The command returns at once, with no `Passphrase to lock the SSH agent:` prompt.

```text expected-result __unverified__
keys lock needs a terminal to ask for a passphrase
```

### 2. Unlock with no terminal

> [!WHY]
>
> This checks `keys unlock` refuses in the same way.

```powershell shell-windows
"" | sshepherd keys unlock
```

> [!NOTE]
>
> The line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.
>
> The command returns at once, with no `Passphrase to unlock the SSH agent:` prompt.

```text expected-result __unverified__
keys unlock needs a terminal to ask for a passphrase
```

> [!TEARDOWN]
>
> No teardown is needed.

> [!NEXT]
>
> [12. Refusals](../12-refusals/README.md)
