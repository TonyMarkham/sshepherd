# 02. Point SSH_AUTH_SOCK At The Agent

> [!PURPOSE]
>
> `sshepherd env` in PowerShell, with `SSH_AUTH_SOCK` naming another pipe, prints one PowerShell line that points it at the Windows agent, and running that line lets `ssh-add` reach the agent.

> [!SETUP]
>
> [S57. Unset SSH_AUTH_SOCK And Free Test Pipe](../common/setup/S57-unset-ssh-auth-sock-and-free-test-pipe.md)

### 1. Point ssh in this console at another pipe

> [!WHY]
>
> Nothing serves this pipe, so `ssh` in this console will not find the Windows agent.

```powershell shell-windows
$env:SSH_AUTH_SOCK = '\\.\pipe\sshepherd-test-nothing'
```

```text expected-result __unverified__
```

### 2. Run env

> [!WHY]
>
> This shows the code `env` prints for PowerShell, its default shell outside Git Bash.

```powershell shell-windows
sshepherd env
```

```text expected-result __unverified__
$env:SSH_AUTH_SOCK = '\\.\pipe\openssh-ssh-agent'
```

### 3. Run env's code in this console

> [!WHY]
>
> This is how you use `env` in PowerShell.

```powershell shell-windows
sshepherd env | Invoke-Expression
"SSH_AUTH_SOCK=$env:SSH_AUTH_SOCK"
```

```text expected-result __unverified__
SSH_AUTH_SOCK=\\.\pipe\openssh-ssh-agent
```

### 4. Check ssh-add reaches the agent

> [!WHY]
>
> This checks the variable now leads `ssh` and `ssh-add` to the Windows agent.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!WARNING]
>
> If it prints `Error connecting to agent`, `ssh-add` did not reach the agent, and the test fails.

> [!EXPECTED]
>
> One line per key the agent holds, each starting with the key's size and its `SHA256:` fingerprint, or `The agent has no identities.` when it holds none.

> [!TEARDOWN]
>
> [T53. Unset SSH_AUTH_SOCK And Free Test Pipe](../common/teardown/T53-unset-ssh-auth-sock-and-free-test-pipe.md)

> [!NEXT]
>
> [03. Write The Fish Line](03-write-the-fish-line.md)
