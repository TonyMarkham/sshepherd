# 02. Git For Windows Agent Not In Use

> [!PURPOSE]
>
> `sshepherd status`, run in PowerShell while a Git for Windows `ssh-agent` is running, lists Git's agent as also found, by its socket file in the temporary folder, and still says `ssh` uses the Windows service, with no warning.

> [!SETUP]
>
> [S55. Git Agent In Git Bash](../common/setup/S55-git-agent-in-git-bash.md)

### 1. Run status

> [!WHY]
>
> In PowerShell `SSH_AUTH_SOCK` is not set, so `ssh` there uses the Windows service.

> [!NOTE]
>
> Run this, and the rest of the test, in the PowerShell console the setup checked, not in Git Bash.

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> There is no `warning:` line and no `next:` line.

```text expected-result __unverified__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Git for Windows' ssh-agent at C:\Users\tony\AppData\Local\Temp\ssh-Vb7mKp3xQe9w\agent.2416
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

### 2. Only if Git's agent was missing from step 1: show Git Bash's temporary folder

> [!WHY]
>
> Git Bash's `/tmp` may not be your Windows temporary folder.

> [!NOTE]
>
> Run this in the Git Bash window, and note what it prints.

```bash shell-windows
cmd //c echo %TEMP%
```

```text expected-result __unverified__
C:\Users\tony\AppData\Local\Temp
```

### 3. Only if Git's agent was missing from step 1: show PowerShell's temporary folder

> [!WHY]
>
> This is compared with step 2.

> [!NOTE]
>
> Run this in the PowerShell console, and note what it prints.

```powershell shell-windows
$env:TEMP
```

```text expected-result __unverified__
C:\Users\tony\AppData\Local\Temp
```

### 4. Check all three lines are on standard output

> [!WHY]
>
> `2>$null` hides only what goes to standard error.

```powershell shell-windows
sshepherd status 2>$null
```

```text expected-result __unverified__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Git for Windows' ssh-agent at C:\Users\tony\AppData\Local\Temp\ssh-Vb7mKp3xQe9w\agent.2416
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

### 5. Confirm the socket file with Windows

> [!WHY]
>
> This checks the file step 1 named is in your Windows temporary folder.

> [!NOTE]
>
> In the path, put the folder and file names step 3 of the setup printed after `/tmp/` in place of `ssh-Vb7mKp3xQe9w\agent.2416`, with a backslash between them.

```powershell shell-windows
Test-Path "$env:TEMP\ssh-Vb7mKp3xQe9w\agent.2416"
```

```text expected-result __unverified__
True
```

> [!TEARDOWN]
>
> [T50. Git Agent In Git Bash](../common/teardown/T50-git-agent-in-git-bash.md)

> [!NEXT]
>
> [03. Find Pageant](03-find-pageant.md)
