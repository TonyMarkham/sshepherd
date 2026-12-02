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

> [!EXPECTED]
>
> Four lines.
>
> `running (automatic) at \\.\pipe\openssh-ssh-agent`.
>
> `also found: Git for Windows' ssh-agent at`, then the socket path as Windows names it: your temporary folder, then the `ssh-` folder and the `agent.` file step 3 of the setup printed, joined by backslashes.
>
> `ssh uses: Git for Windows' ssh-agent at` and the same path.
>
> `warning: ssh uses Git for Windows' ssh-agent, not the agent sshepherd manages`.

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

> [!EXPECTED]
>
> A Windows path, starting with a drive letter, that ends in the `ssh-` folder and `agent.` file step 3 of the setup printed; it may use `/` in place of `\`.
>
> If it prints anything else, such as the `/tmp/` path itself or `%SSH_AUTH_SOCK%` unchanged, note it in your report.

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

> [!EXPECTED]
>
> The first three lines of step 1, with your own paths: `running (automatic) at \\.\pipe\openssh-ssh-agent`, the `also found:` line and the `ssh uses:` line.
>
> The `warning:` line is gone.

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

> [!EXPECTED]
>
> A table with an `Id` and a `Path` column, and two rows: one with a blank Path, the Windows service's agent, and one whose Id is the Windows process ID step 3 of the setup printed on its last line, with its Path in Git's folder, such as `C:\Program Files\Git\usr\bin\ssh-agent.exe`.
>
> The process IDs differ on every run.
>
> The Windows service's agent's Path may show `C:\WINDOWS\System32\OpenSSH\ssh-agent.exe` instead of being blank, depending on your rights.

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

> [!EXPECTED]
>
> One number: the Id of the Windows service's row in step 4.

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
