# 01. Git For Windows Agent In Use

> [!NOTE]
>
> This test is optional. It needs Git for Windows, with Git Bash. If you don't
> have it, skip this test and Git For Windows Agent Not In Use, which needs it
> too: go on to [03. Find Pageant](03-find-pageant.md).

## Purpose

This test checks that `sshepherd status`, run where `SSH_AUTH_SOCK` names Git
for Windows' own `ssh-agent`, lists that agent as also found, says `ssh` uses
it, and warns on standard error that `ssh` uses an agent sshepherd doesn't
manage, while leaving Git's agent untouched. It passes when the output
matches, the warning is on standard error, and Git's agent still answers.

The definition says a conflict is shown "with its fix", but the warning it
words names no fix. This test checks the worded warning; the fix is an open
question in the definition, not a failure here.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- Git for Windows installed, with Git Bash.
- A new Git Bash window, in which no agent has been started yet.
- No elevated rights are needed.

## Setup

This test starts a Git for Windows `ssh-agent` in one Git Bash window, and
changes nothing else. Run these in Git Bash.

### S1. Check that this Git Bash window has no agent

First check that this window has no agent yet.

```bash shell-windows
[ -z "$SSH_AUTH_SOCK" ] && echo "SSH_AUTH_SOCK is not set" || echo "SSH_AUTH_SOCK is already set: open a new Git Bash window"
```

> [!WARNING]
>
> If it says `SSH_AUTH_SOCK is already set`, close the window, open a new one,
> and check again.

```text expected-result __reconstructed__
SSH_AUTH_SOCK is not set
```

### S2. Start Git's agent

Then start Git's agent in this window, and show where it listens. Keep this
output: the Procedure and Cleanup use the IDs and names it prints. Keep this
window open until Cleanup, which stops the agent from it.

```bash shell-windows
eval "$(ssh-agent -s)"
echo "$SSH_AUTH_SOCK"
cat /proc/$SSH_AGENT_PID/winpid
```

> [!NOTE]
>
> The first line is Git Bash's own process ID for the agent, and the last line
> is the ID Windows gives the same process. Both IDs, the folder name after
> `ssh-` and the number after `agent.` differ on every run.

```text expected-result __reconstructed__
Agent pid 1835
/tmp/ssh-q8LZr2bTfX1c/agent.1834
14872
```

## Procedure

### 1. Run status in Git Bash

In the same Git Bash window, change to the root of the sshepherd repository,
then run the build under test by its path. `/d/git/sshepherd` is an example:
use the path of your own copy.

```bash shell-windows
cd /d/git/sshepherd
./target/release/sshepherd.exe status
```

> [!NOTE]
>
> The path is Git Bash's `/tmp` folder as Windows names it: your temporary
> folder, with the folder and file names Setup printed. Your home folder shows
> in place of `C:\Users\tester`.
>
> There is no `next:` line, because the Windows agent is running.

```text expected-result __reconstructed__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Git for Windows' ssh-agent at C:\Users\tester\AppData\Local\Temp\ssh-q8LZr2bTfX1c\agent.1834
ssh uses: Git for Windows' ssh-agent at C:\Users\tester\AppData\Local\Temp\ssh-q8LZr2bTfX1c\agent.1834
warning: ssh uses Git for Windows' ssh-agent, not the agent sshepherd manages
```

### 2. Check the SSH_AUTH_SOCK value sshepherd sees

Only if step 1 showed no Git for Windows line, run this in the same Git Bash
window and note what it prints, which is the value sshepherd sees. Otherwise
go on to step 3.

```bash shell-windows
cmd //c echo %SSH_AUTH_SOCK%
```

> [!EXPECTED]
>
> A correct value is a Windows path, starting with a drive letter, that ends in
> the `ssh-` folder and `agent.` file Setup printed, such as
> `C:\Users\tester\AppData\Local\Temp\ssh-q8LZr2bTfX1c\agent.1834`; it may use
> `/` in place of `\`. If it prints anything else, such as the `/tmp/` path
> itself or `%SSH_AUTH_SOCK%` unchanged, note it in your report.

### 3. Check the warning is on standard error

`2>/dev/null` hides what goes to standard error, so a `warning:` line on
standard error does not show.

```bash shell-windows
./target/release/sshepherd.exe status 2>/dev/null
```

> [!NOTE]
>
> Your own paths show in place of the ones below, as in step 1. The `warning:`
> line is gone.

```text expected-result __reconstructed__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Git for Windows' ssh-agent at C:\Users\tester\AppData\Local\Temp\ssh-q8LZr2bTfX1c\agent.1834
ssh uses: Git for Windows' ssh-agent at C:\Users\tester\AppData\Local\Temp\ssh-q8LZr2bTfX1c\agent.1834
```

### 4. Confirm with Windows that there are two agents

Run this in a PowerShell console.

```powershell shell-windows
Get-Process ssh-agent | Select-Object Id, Path
(Get-CimInstance Win32_Service -Filter "Name='ssh-agent'").ProcessId
```

> [!NOTE]
>
> The process IDs differ on every run. The row whose Id matches the last line
> is the Windows service's agent; its Path may show
> `C:\WINDOWS\System32\OpenSSH\ssh-agent.exe` instead of being blank,
> depending on your rights. The other row's Id is the Windows process ID Setup
> printed on its last line, and its Path is in Git's folder.

```text expected-result __reconstructed__
   Id Path
   -- ----
 4120
14872 C:\Program Files\Git\usr\bin\ssh-agent.exe
4120
```

### 5. Confirm Git's agent is untouched

Run this back in the Git Bash window. It uses Git's own `ssh-add`, which talks
to the agent `SSH_AUTH_SOCK` names.

```bash shell-windows
ssh-add -l
```

> [!NOTE]
>
> Git's agent still answers, and holds no keys because it was just started.

```text expected-result __reconstructed__
The agent has no identities.
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Stop Git's agent

Stop Git's agent. If the Git Bash window Setup used is still open, run this in
it. It stops only the agent that window started, which it names by
`SSH_AGENT_PID`.

```bash shell-windows
eval "$(ssh-agent -k)"
```

> [!NOTE]
>
> The process ID is the first one Setup printed, after `Agent pid`.

```text expected-result __reconstructed__
Agent pid 1835 killed
```

### C2. Stop Git's agent from PowerShell

Only if that Git Bash window is gone, stop the agent from PowerShell instead.
In the `$agentId` line, put the Windows process ID Setup printed on its last
line in place of `14872`. This stops the process only if it is an
`ssh-agent.exe` in a `Git` folder, and otherwise stops nothing and says why.

```powershell shell-windows
& {
    $agentId = 14872
    $process = Get-Process -Id $agentId -ErrorAction SilentlyContinue
    if (-not $process) { Write-Warning "no process $agentId is running, so there is nothing to stop"; return }
    if ($process.Path -notmatch '\\git\\.*\\ssh-agent\.exe$') { throw "process $agentId is $($process.Path), not Git's ssh-agent, so it was left running" }
    Stop-Process -Id $agentId
}
```

> [!EXPECTED]
>
> This prints nothing when it stops Git's agent. If no process has that ID, it
> prints only a warning that there is nothing to stop.

### C3. Delete the agent's socket folder

Only if you stopped the agent from PowerShell: that leaves its socket folder
behind, so delete it, if it is still there. In both lines, put the folder
name Setup printed after `/tmp/` in place of `ssh-q8LZr2bTfX1c`. Git Bash's
`/tmp` is your Windows temporary folder, `$env:TEMP`.

```powershell shell-windows
if (Test-Path "$env:TEMP\ssh-q8LZr2bTfX1c") { Remove-Item "$env:TEMP\ssh-q8LZr2bTfX1c" -Recurse }
Test-Path "$env:TEMP\ssh-q8LZr2bTfX1c"
```

```text expected-result __reconstructed__
False
```

### C4. Confirm only the Windows service's agent is left

Then confirm, in a PowerShell console, that only the Windows service's agent
is left.

```powershell shell-windows
Get-Process ssh-agent | Select-Object Id, Path
(Get-CimInstance Win32_Service -Filter "Name='ssh-agent'").ProcessId
```

> [!NOTE]
>
> The process ID differs on every run, and is the same on both lines. The Path
> may show `C:\WINDOWS\System32\OpenSSH\ssh-agent.exe` instead of being blank,
> depending on your rights.

```text expected-result __reconstructed__
  Id Path
  -- ----
4120
4120
```

Close the Git Bash window, if it is still open.

### C5. Next

Go on to [02. Git For Windows Agent Not In Use](02-git-for-windows-agent-not-in-use.md).
