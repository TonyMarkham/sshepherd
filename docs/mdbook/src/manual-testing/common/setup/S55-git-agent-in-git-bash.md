# S55. Git Agent In Git Bash Setup

> [!PURPOSE]
>
> Checks the console is not elevated, then starts a Git for Windows `ssh-agent` in a new Git Bash window and records its Windows process ID and socket folder for the teardown.

### 1. Check this console is not elevated

> [!WHY]
>
> The tests run from an ordinary console, one opened without **Run as administrator**.

```powershell shell-windows
([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
```

> [!WARNING]
>
> If it prints `True`, close this console, open an ordinary one, and start this setup again.
>
> Do not go on until it prints `False`.

```text expected-result __unverified__
False
```

### 2. Let this console run the build as sshepherd

> [!WHY]
>
> [02. Git For Windows Agent Not In Use](../../14-other-agents/02-git-for-windows-agent-not-in-use.md) types `sshepherd` in this console, which a new console does not know.

> [!NOTE]
>
> Run this at the root of the sshepherd repository, the folder you built in [00. Before You Start](../../00-before-you-start/00-before-you-start.md).

```powershell shell-windows
Set-Alias sshepherd (Resolve-Path .\target\release\sshepherd.exe)
```

> [!WARNING]
>
> If it prints an error, this console is not at the root of the repository: change to it, then run this step again.

```text expected-result __unverified__
```

### 3. Start Git's agent and record it

> [!WHY]
>
> The test needs Git for Windows' own `ssh-agent` running, and the teardown needs its Windows process ID and socket folder to stop it and clean up if this window is gone.

> [!NOTE]
>
> Open a new Git Bash window, run this there, and keep that window open until the teardown, which stops the agent from it.
>
> This stops with an error, and starts nothing, if a record from an earlier test is still there.
>
> If `ssh-agent` fails to start, this says so and records nothing.
>
> Otherwise it also writes the Windows process ID and the socket folder to `/tmp/sshepherd-test-git-agent.txt`, which step 4 reads back.

```bash shell-windows
if [ -e /tmp/sshepherd-test-git-agent.txt ]; then
    echo "error: /tmp/sshepherd-test-git-agent.txt is left from an earlier test; run the T50. Git Agent In Git Bash Teardown first" >&2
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
> If it stopped because the record is there, run the [T50. Git Agent In Git Bash Teardown](../teardown/T50-git-agent-in-git-bash.md), then start this setup again.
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

### 4. Check the record from PowerShell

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
> If it says the path does not exist, Git Bash's `/tmp` is not your Windows temporary folder: run step 1 of the [T50. Git Agent In Git Bash Teardown](../teardown/T50-git-agent-in-git-bash.md) in the Git Bash window, close that window, and skip both Git for Windows tests.

> [!EXPECTED]
>
> Two lines.
>
> The Windows process ID, the last line step 3 printed.
>
> The socket folder as Windows names it: your temporary folder, then the `ssh-` folder name step 3 printed, joined by a backslash.
