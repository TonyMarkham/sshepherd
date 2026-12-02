# T50. Git Agent In Git Bash Teardown

> [!PURPOSE]
>
> Stops the Git for Windows `ssh-agent` the setup started, deletes its socket folder if it is left and the setup's record, and checks only the Windows service's agent is running.
>
> It ends by checking that the machine is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Stop Git's agent

> [!WHY]
>
> This stops the agent the setup started, by the `SSH_AGENT_PID` its window holds, and deletes the setup's record once the agent is stopped.

> [!NOTE]
>
> Run this in the Git Bash window the setup used, if it is still open; if it is gone, skip to step 2.
>
> It stops only the agent that window started, and deletes the record only if that worked.

```bash shell-windows
out="$(ssh-agent -k)" && eval "$out" && rm /tmp/sshepherd-test-git-agent.txt
```

> [!EXPECTED]
>
> One line: `Agent pid`, the first process ID step 3 of the setup printed, then `killed`.

### 2. Only if the Git Bash window is gone: stop Git's agent from PowerShell

> [!WHY]
>
> Without its window, the agent can be stopped only by the Windows process ID the setup recorded.

> [!NOTE]
>
> Run this in a PowerShell console.
>
> This stops the recorded process only if it is an `ssh-agent.exe` in a `Git` folder, and otherwise stops nothing and says why.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-git-agent.txt"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so there is no recorded agent to stop"; return }
    $agentId = [int](Get-Content $record)[0]
    $process = Get-Process -Id $agentId -ErrorAction SilentlyContinue
    if (-not $process) { Write-Warning "no process $agentId is running, so there is nothing to stop"; return }
    if ($process.Path -notmatch '\\git\\.*\\ssh-agent\.exe$') { throw "process $agentId is $($process.Path), not Git's ssh-agent, so it was left running" }
    Stop-Process -Id $agentId
}
```

> [!NOTE]
>
> If there is no record, or no process has the recorded ID, it prints only a warning that there is nothing to stop.

```text expected-result __unverified__
```

### 3. Only if you did step 2: delete the agent's socket folder and the record

> [!WHY]
>
> Stopping the agent from PowerShell leaves its socket folder behind, and the record is no longer needed once the folder is gone.

> [!NOTE]
>
> This deletes only the folder the setup recorded, and only if its name starts `ssh-`.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-git-agent.txt"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so the socket folder is not known and nothing is deleted"; return }
    $folder = (Get-Content $record)[1]
    if ((Split-Path $folder -Leaf) -notlike 'ssh-*') { throw "$folder is not an ssh-agent socket folder, so nothing was deleted" }
    if (Test-Path $folder) { Remove-Item $folder -Recurse }
    if (Test-Path $folder) { throw "$folder is still there, so the record was kept" }
    Remove-Item $record
}
```

> [!NOTE]
>
> If there is no record, it prints only a warning that nothing is deleted.

```text expected-result __unverified__
```

### 4. Close the Git Bash window, if it is still open

> [!WHY]
>
> The window holds `SSH_AUTH_SOCK` for an agent that is gone.

> [!EXPECTED]
>
> The Git Bash window closes.

### 5. Confirm the record is gone

> [!WHY]
>
> This checks that step 1 or step 3 deleted it, so the next run of the setup can write its own.

> [!NOTE]
>
> Run this in a PowerShell console.

```powershell shell-windows
Test-Path "$env:TEMP\sshepherd-test-git-agent.txt"
```

```text expected-result __unverified__
False
```

### 6. Confirm only the Windows service's agent is left

> [!WHY]
>
> This checks Git's agent is gone.

> [!NOTE]
>
> Run this in the same PowerShell console.

```powershell shell-windows
Get-Process ssh-agent | Select-Object Id, Path
```

> [!EXPECTED]
>
> A table with an `Id` and a `Path` column, and one row: the Windows service's agent.
>
> The process IDs differ on every run.
>
> The Windows service's agent's Path may show `C:\WINDOWS\System32\OpenSSH\ssh-agent.exe` instead of being blank, depending on your rights.

### 7. Confirm that row is the Windows service's

> [!WHY]
>
> The Windows service names its own process ID.

```powershell shell-windows
(Get-CimInstance Win32_Service -Filter "Name='ssh-agent'").ProcessId
```

> [!EXPECTED]
>
> One number: the process ID step 6 listed.

### 8. Confirm the agent is running and starts at boot

> [!WHY]
>
> This checks that the agent is back at the baseline: running, and starting at boot.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!WARNING]
>
> If this or any step above differs from its expected result, the machine is not back at the baseline: do not start the next test.
>
> Run this teardown again, then [01. Windows SSH Agent](../../00-before-you-start/01-windows-ssh-agent.md) or [02. Git For Windows Agent](../../00-before-you-start/02-git-for-windows-agent.md) for whatever still differs.

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```
