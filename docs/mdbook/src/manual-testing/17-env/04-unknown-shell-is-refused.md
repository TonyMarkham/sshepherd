# 04. An Unknown Shell Is Refused

> [!PURPOSE]
>
> `sshepherd env --shell ksh` refuses with an error naming the shells it knows, on standard error, and prints no code.

> [!SETUP]
>
> [S52. Ordinary Console](../common/setup/S52-ordinary-console.md)

### 1. Run env for a shell it doesn't know

> [!WHY]
>
> `env` writes code only for bash, zsh, fish and PowerShell, so any other name must be refused rather than guessed at.

```powershell shell-windows
sshepherd env --shell ksh
```

> [!NOTE]
>
> The line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.

```text expected-result __unverified__
unknown shell ksh; give --shell bash, zsh, fish or powershell
```

### 2. Check nothing reaches standard output

> [!WHY]
>
> `2>$null` hides what goes to standard error, so piping `env` into `Invoke-Expression` would run nothing.

```powershell shell-windows
sshepherd env --shell ksh 2>$null
```

```text expected-result __unverified__
```

> [!TEARDOWN]
>
> [T47. Ordinary Console](../common/teardown/T47-ordinary-console.md)

> [!NEXT]
>
> [05. Start The Agent First](05-start-the-agent-first.md)
