# Git Agent In Git Bash Setup

> [!PURPOSE]
>
> Checks the console, that no other SSH agent is running, and that `ssh` in this console uses the Windows agent, then starts a Git for Windows `ssh-agent` in a new Git Bash window and records its Windows process ID and socket folder for the teardown.

### 1. Check you have Git for Windows

> [!WHY]
>
> This test is optional, and needs Git for Windows, with Git Bash.

> [!WARNING]
>
> If you don't have it, skip [01. Git For Windows Agent In Use](../../14-other-agents/01-git-for-windows-agent-in-use.md) and [02. Git For Windows Agent Not In Use](../../14-other-agents/02-git-for-windows-agent-not-in-use.md), which both need it: go on to [03. Find Pageant](../../14-other-agents/03-find-pageant.md).

> [!EXPECTED]
>
> You have Git for Windows, with Git Bash.

### 2. Check that 01. Report A Running Agent has passed

> [!WHY]
>
> That test shows what `status` prints with no other agent, which this test's results build on.

> [!WARNING]
>
> If it did not pass, skip this test and note in your report why: nothing has been changed yet, so there is nothing to tear down.

> [!EXPECTED]
>
> Your report records [01. Report A Running Agent](../../01-status/01-report-a-running-agent.md) as passed.

### 3. Check this console is not elevated

> [!WHY]
>
> The tests run from an ordinary console, one opened without **Run as administrator**.

```powershell shell-windows
([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
```

> [!WARNING]
>
> If it prints `True`, close this console, open an ordinary one, change to the root of the repository, set the `sshepherd` alias as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) says, and check again.
>
> Do not go on until it prints `False`.

```text expected-result __unverified__
False
```

### 4. Check that no other SSH agent is running

> [!WHY]
>
> Another running agent changes what `sshepherd status` prints, and the test expects only the Windows service.

```powershell shell-windows
Get-Process ssh-agent, pageant -ErrorAction SilentlyContinue | Select-Object Name, Id
```

> [!WARNING]
>
> If it lists `pageant`, or more than one `ssh-agent`, stop here: close that program, then start this setup again.
>
> The test starts its own other agent later; none may be running yet.

> [!EXPECTED]
>
> A table with a `Name` and an `Id` column, and one row: `ssh-agent`, with its process ID.
>
> The process ID varies between runs.

### 5. Check that ssh has no IdentityAgent setting

> [!WHY]
>
> An `IdentityAgent` setting points `ssh` at another agent, and the test expects `ssh` to use the Windows service.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent '
```

> [!WARNING]
>
> If it prints an `identityagent` line, stop here: the test needs no `IdentityAgent` line in `~/.ssh/config`.

```text expected-result __unverified__
```

### 6. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> `SSH_AUTH_SOCK` points `ssh` at another agent, and the test expects `ssh` in this console to look for the Windows pipe.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 7. Check that a new Git Bash window has no agent

> [!WHY]
>
> The test starts its own Git agent in this window.

> [!NOTE]
>
> Open a new Git Bash window, and run this there.

```bash shell-windows
[ -z "$SSH_AUTH_SOCK" ] && echo "SSH_AUTH_SOCK is not set" || echo "SSH_AUTH_SOCK is already set: open a new Git Bash window"
```

> [!WARNING]
>
> If it says `SSH_AUTH_SOCK is already set`, close the window, open a new one, and check again.

```text expected-result __unverified__
SSH_AUTH_SOCK is not set
```

### 8. Start Git's agent and record it

> [!WHY]
>
> The test needs Git for Windows' own `ssh-agent` running, and the teardown needs its Windows process ID and socket folder to stop it and clean up if this window is gone.

> [!NOTE]
>
> Run this in the same Git Bash window, and keep that window open until the teardown, which stops the agent from it.
>
> This stops with an error, and starts nothing, if a record from an earlier test is still there.
>
> If `ssh-agent` fails to start, this says so and records nothing.
>
> Otherwise it also writes the Windows process ID and the socket folder to `/tmp/sshepherd-test-git-agent.txt`, which step 9 reads back.

```bash shell-windows
if [ -e /tmp/sshepherd-test-git-agent.txt ]; then
    echo "error: /tmp/sshepherd-test-git-agent.txt is left from an earlier test; run the Git Agent In Git Bash Teardown first" >&2
elif ! out="$(ssh-agent -s)"; then
    echo "error: ssh-agent did not start, so nothing was recorded" >&2
else
    eval "$out"
    echo "$SSH_AUTH_SOCK"
    cat "/proc/$SSH_AGENT_PID/winpid"
    { cat "/proc/$SSH_AGENT_PID/winpid"; cygpath -w "$(dirname "$SSH_AUTH_SOCK")"; } > /tmp/sshepherd-test-git-agent.txt
fi
```

> [!WARNING]
>
> If it stopped because the record is there, run the [Git Agent In Git Bash Teardown](../teardown/git-agent-in-git-bash.md), then start this setup again.
>
> If it says `ssh-agent did not start`, close the Git Bash window and skip both Git for Windows tests: nothing was started or recorded, so there is nothing to tear down.

> [!EXPECTED]
>
> Three lines.
>
> `Agent pid` and Git Bash's own process ID for the agent.
>
> The socket path: `/tmp/ssh-` and a folder name, then `/agent.` and a number.
>
> The ID Windows gives the same process.
>
> Both IDs, the folder name after `ssh-` and the number after `agent.` differ on every run: keep this output, because the test uses them.

### 9. Check the record from PowerShell

> [!WHY]
>
> The teardown reads the record from PowerShell, as `$env:TEMP\sshepherd-test-git-agent.txt`, when the Git Bash window is gone.

> [!NOTE]
>
> Run this in your PowerShell console.

```powershell shell-windows
Get-Content "$env:TEMP\sshepherd-test-git-agent.txt"
```

> [!WARNING]
>
> If it says the path does not exist, Git Bash's `/tmp` is not your Windows temporary folder: run step 1 of the [Git Agent In Git Bash Teardown](../teardown/git-agent-in-git-bash.md) in the Git Bash window, close that window, and skip both Git for Windows tests.

> [!EXPECTED]
>
> Two lines.
>
> The Windows process ID, the last line step 8 printed.
>
> The socket folder as Windows names it: your temporary folder, then the `ssh-` folder name step 8 printed, joined by a backslash.
