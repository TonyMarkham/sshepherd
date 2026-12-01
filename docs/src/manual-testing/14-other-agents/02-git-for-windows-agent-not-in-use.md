# 02. Git For Windows Agent Not In Use

> [!NOTE]
>
> This test is optional. It needs Git for Windows, with Git Bash. If you don't
> have it, skip this test: go on to [03. Find Pageant](03-find-pageant.md).

## Purpose

This test checks that `sshepherd status`, run in PowerShell while a Git for
Windows `ssh-agent` is running, lists Git's agent as also found, by its socket
file in the temporary folder, and still says `ssh` uses the Windows service,
with no warning. It passes when the output matches.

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
changes nothing else. Run these in Git Bash, except the `$env:SSH_AUTH_SOCK`
check, which runs in PowerShell.

### S1. Check that this Git Bash window has no agent

First check that this Git Bash window has no agent yet.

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

### S2. Check that SSH_AUTH_SOCK is not set in PowerShell

Then, in the PowerShell console you run the Procedure in, check that
`SSH_AUTH_SOCK` is not set there, so `ssh` in that console looks for the
Windows pipe.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

> [!WARNING]
>
> If it prints anything, open a new PowerShell console, change to the root of
> the repository, set the `sshepherd` alias as
> [Before You Start](../README.md#before-you-start) says, and check again
> there.

> [!EXPECTED]
>
> Nothing is printed.

### S3. Start Git's agent

Then, back in the Git Bash window, start Git's agent, and show where it
listens. Keep this output: the Procedure and Cleanup use the IDs and names it
prints. Keep this window open until Cleanup, which stops the agent from it.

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
Agent pid 2417
/tmp/ssh-Vb7mKp3xQe9w/agent.2416
9356
```

## Procedure

### 1. Run status

Run this, and the rest of the Procedure, in the PowerShell console Setup
checked, not in Git Bash.

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> The path is Git Bash's `/tmp` folder as Windows names it: your temporary
> folder, with the folder and file names Setup printed. Your home folder shows
> in place of `C:\Users\tester`. There is no `warning:` line and no `next:`
> line.

```text expected-result __reconstructed__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Git for Windows' ssh-agent at C:\Users\tester\AppData\Local\Temp\ssh-Vb7mKp3xQe9w\agent.2416
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

Only if Git's agent was missing from the output, Git Bash's `/tmp` may not be
your Windows temporary folder. Run these two checks, and note what each prints.
First this, in the Git Bash window:

```bash shell-windows
cmd //c echo %TEMP%
```

> [!EXPECTED]
>
> A Windows path to a temporary folder, such as
> `C:\Users\tester\AppData\Local\Temp`.

And this in the PowerShell console:

```powershell shell-windows
$env:TEMP
```

> [!EXPECTED]
>
> Both checks should name the same folder. If they name different folders,
> note both in your report.

### 2. Check all three lines are on standard output

```powershell shell-windows
sshepherd status 2>$null
```

> [!NOTE]
>
> Your own path shows in place of the one below, as in step 1.

```text expected-result __reconstructed__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Git for Windows' ssh-agent at C:\Users\tester\AppData\Local\Temp\ssh-Vb7mKp3xQe9w\agent.2416
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm the socket file with Windows

Check that the socket file Setup printed, which step 1 named, is in your
Windows temporary folder. In the path, put the folder and file names Setup
printed after `/tmp/` in place of `ssh-Vb7mKp3xQe9w\agent.2416`, with a
backslash between them.

```powershell shell-windows
Test-Path "$env:TEMP\ssh-Vb7mKp3xQe9w\agent.2416"
```

```text expected-result __reconstructed__
True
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
Agent pid 2417 killed
```

### C2. Stop Git's agent from PowerShell

Only if that Git Bash window is gone, stop the agent from PowerShell instead.
In the `$agentId` line, put the Windows process ID Setup printed on its last
line in place of `9356`. This stops the process only if it is an
`ssh-agent.exe` in a `Git` folder, and otherwise stops nothing and says why.

```powershell shell-windows
& {
    $agentId = 9356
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
name Setup printed after `/tmp/` in place of `ssh-Vb7mKp3xQe9w`. Git Bash's
`/tmp` is your Windows temporary folder, `$env:TEMP`.

```powershell shell-windows
if (Test-Path "$env:TEMP\ssh-Vb7mKp3xQe9w") { Remove-Item "$env:TEMP\ssh-Vb7mKp3xQe9w" -Recurse }
Test-Path "$env:TEMP\ssh-Vb7mKp3xQe9w"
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

Go on to [03. Find Pageant](03-find-pageant.md).
