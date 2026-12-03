# 01. Git For Windows Agent In Use

> [!PURPOSE]
>
> `sshepherd status`, run where `SSH_AUTH_SOCK` names Git for Windows' own `ssh-agent`, lists that agent as also found, says `ssh` uses it, and warns on standard error that `ssh` uses an agent sshepherd doesn't manage, while leaving Git's agent untouched.

> [!SETUP]
>
> [S55. Git Agent In Git Bash](../common/setup/S55-git-agent-in-git-bash.md)

### 1. Run status in Git Bash

> [!WHY]
>
> In Git Bash, `SSH_AUTH_SOCK` names Git's agent, so `ssh` there uses it.

> [!NOTE]
>
> In the same Git Bash window, change to the root of the sshepherd repository, then run the build under test by its path.
>
> `/d/git/sshepherd` is an example: use the path of your own copy.

```bash shell-windows
cd /d/git/sshepherd
./target/release/sshepherd.exe status
```

> [!NOTE]
>
> There is no `next:` line, because the Windows agent is running.

```text expected-result __unverified__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Git for Windows' ssh-agent at C:\Users\tony\AppData\Local\Temp\ssh-Vb7mKp3xQe9w\agent.2416
ssh uses: Git for Windows' ssh-agent at C:\Users\tony\AppData\Local\Temp\ssh-Vb7mKp3xQe9w\agent.2416
warning: ssh uses Git for Windows' ssh-agent, not the agent sshepherd manages
```

### 2. Only if step 1 showed no Git for Windows line: check the SSH_AUTH_SOCK value sshepherd sees

> [!WHY]
>
> This shows the value sshepherd read, for your report.

> [!NOTE]
>
> Run this in the same Git Bash window, and note what it prints; otherwise go on to step 3.

```bash shell-windows
cmd //c echo %SSH_AUTH_SOCK%
```

```text expected-result __unverified__
C:/Users/tony/AppData/Local/Temp/ssh-Vb7mKp3xQe9w/agent.2416
```

### 3. Check the warning is on standard error

> [!WHY]
>
> `2>/dev/null` hides what goes to standard error, so a `warning:` line there does not show.

> [!NOTE]
>
> The definition says a conflict is shown "with its fix", but the warning it words names no fix.
>
> This test checks the worded warning; the fix is an open question in the definition, not a failure here.

```bash shell-windows
./target/release/sshepherd.exe status 2>/dev/null
```

```text expected-result __unverified__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Git for Windows' ssh-agent at C:\Users\tony\AppData\Local\Temp\ssh-Vb7mKp3xQe9w\agent.2416
ssh uses: Git for Windows' ssh-agent at C:\Users\tony\AppData\Local\Temp\ssh-Vb7mKp3xQe9w\agent.2416
```

### 4. Confirm with Windows that there are two agents

> [!WHY]
>
> This checks Git's agent runs beside the Windows service's.

> [!NOTE]
>
> Run this in a PowerShell console.

```powershell shell-windows
Get-Process ssh-agent | Select-Object Id, Path
```

```text expected-result __unverified__
   Id Path
   -- ----
 4012
14872 C:\Program Files\Git\usr\bin\ssh-agent.exe
```

### 5. Confirm which row is the Windows service's

> [!WHY]
>
> The Windows service names its own process ID.

> [!NOTE]
>
> Run this in the same PowerShell console.

```powershell shell-windows
(Get-CimInstance Win32_Service -Filter "Name='ssh-agent'").ProcessId
```

```text expected-result __unverified__
4012
```

### 6. Confirm Git's agent is untouched

> [!WHY]
>
> Git's own `ssh-add` talks to the agent `SSH_AUTH_SOCK` names.

> [!NOTE]
>
> Run this back in the Git Bash window.

```bash shell-windows
ssh-add -l
```

> [!NOTE]
>
> Git's agent still answers, and holds no keys because it was just started.

```text expected-result __unverified__
The agent has no identities.
```

> [!TEARDOWN]
>
> [T50. Git Agent In Git Bash](../common/teardown/T50-git-agent-in-git-bash.md)

> [!NEXT]
>
> [02. Git For Windows Agent Not In Use](02-git-for-windows-agent-not-in-use.md)
