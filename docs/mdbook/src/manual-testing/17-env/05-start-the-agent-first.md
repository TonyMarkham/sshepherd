# 05. Start The Agent First

> [!PURPOSE]
>
> `sshepherd env --start` starts a stopped agent before printing, with what `start` says sent to standard error, so standard output holds only the code, or nothing.

> [!SETUP]
>
> [S02. Stopped Agent](../common/setup/S02-stopped-agent.md)

### 1. Run env with start

> [!WHY]
>
> `--start` lets one line in a shell's startup file start the agent and set the variable.

```powershell shell-windows
sshepherd env --start
```

> [!NOTE]
>
> Both lines go to standard error: `SSH_AUTH_SOCK` is unset in this console, so there is no code to print.

```text expected-result __unverified__
started the SSH agent at \\.\pipe\openssh-ssh-agent
nothing to set: ssh finds the SSH agent without SSH_AUTH_SOCK
```

### 2. Check standard output is still empty

> [!WHY]
>
> `2>$null` hides what goes to standard error, so this shows that nothing `start` says reaches the code.

```powershell shell-windows
sshepherd env --start 2>$null
```

```text expected-result __unverified__
```

### 3. Confirm with Windows that the agent is running

> [!WHY]
>
> This checks step 1 started the agent.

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
> [T01. Stopped Agent](../common/teardown/T01-stopped-agent.md)

> [!NEXT]
>
> [06. Git Bash Gets No Code](06-git-bash-gets-no-code.md)
