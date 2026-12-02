# 01. Report A Running Agent

> [!PURPOSE]
>
> `sshepherd status` reports a running agent that starts at boot with its state, startup type and pipe, and as the agent `ssh` uses, with no next step and no warning.

> [!SETUP]
>
> [Default Agent](../common/setup/default-agent.md)

### 1. Run status

> [!WHY]
>
> This checks what `status` reports for a running agent that starts at boot.

```powershell shell-windows
sshepherd status
```

```text expected-result
running (automatic) at \\.\pipe\openssh-ssh-agent
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

### 2. Check both lines are on standard output

> [!WHY]
>
> This checks that `status` writes its report to standard output, not standard error.

```powershell shell-windows
sshepherd status 2>$null
```

```text expected-result
running (automatic) at \\.\pipe\openssh-ssh-agent
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm the state and startup type with Windows

> [!WHY]
>
> This checks that the state and startup type in step 1 match what Windows reports.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result

 Status StartType
 ------ ---------
Running Automatic

```

### 4. Confirm the pipe with Windows

> [!WHY]
>
> This checks that the pipe step 1 names exists.

```powershell shell-windows
Test-Path \\.\pipe\openssh-ssh-agent
```

```text expected-result
True
```

### 5. Show the service's process ID

> [!WHY]
>
> Step 6 compares this process ID with every running `ssh-agent`.

```powershell shell-windows
(Get-CimInstance Win32_Service -Filter "Name='ssh-agent'").ProcessId
```

> [!NOTE]
>
> The process ID varies between runs, so yours differs from the one below.

```text expected-result
4120
```

### 6. Show every ssh-agent process ID

> [!WHY]
>
> This checks that the service's process is the only `ssh-agent` running.

```powershell shell-windows
(Get-Process ssh-agent).Id
```

> [!NOTE]
>
> The process ID varies between runs, so yours differs from the one below.

> [!WARNING]
>
> If it prints more than one number, or not the number step 5 printed, this step fails.

```text expected-result
4120
```

> [!TEARDOWN]
>
> [Default Agent](../common/teardown/default-agent.md)

> [!NEXT]
>
> [02. Command Line](../02-command-line/README.md)
