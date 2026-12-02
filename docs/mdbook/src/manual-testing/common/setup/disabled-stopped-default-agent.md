# Disabled Stopped Default Agent Setup

> [!PURPOSE]
>
> Makes `ssh` use the Windows `ssh-agent` service and no other agent, after recording `SSH_AUTH_SOCK`, then records the agent's state and startup type, disables the agent and stops it, so a test starts from a stopped, disabled agent.

### 1. Check that no other SSH agent is running

> [!WHY]
>
> Another running agent changes what `sshepherd status` prints, and the test expects only the Windows service.

```powershell shell-windows
Get-Process ssh-agent, pageant -ErrorAction SilentlyContinue | Select-Object Name, Id
```

> [!WARNING]
>
> If it lists `pageant`, or more than one `ssh-agent`, stop here: close that program, then start this setup again.

> [!EXPECTED]
>
> A table with a `Name` and an `Id` column, and one row: `ssh-agent`, with its process ID.
>
> The process ID varies between runs.

### 2. Check that ssh has no IdentityAgent setting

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

### 3. Record SSH_AUTH_SOCK

> [!WHY]
>
> The teardown compares `SSH_AUTH_SOCK` with this value after step 4 removes it.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

If `SSH_AUTH_SOCK` is not set:

```text expected-result __unverified__
```

If `SSH_AUTH_SOCK` is set:

> [!EXPECTED]
>
> Its path, which varies between machines.
>
> Keep it: the teardown compares against it.

### 4. Take SSH_AUTH_SOCK out of this console

> [!WHY]
>
> With `SSH_AUTH_SOCK` unset, `ssh` uses the Windows service's pipe, as the test expects.

> [!NOTE]
>
> Run the rest of the test in this console: a new console gets `SSH_AUTH_SOCK` back if it is set for your account.

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK -ErrorAction SilentlyContinue
```

```text expected-result __unverified__
```

### 5. Record the agent's state and startup type

> [!WHY]
>
> The teardown puts back the state and startup type recorded here.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run the $(@(Get-Content $record)[1]) first" }
    $service = Get-Service ssh-agent
    "$($service.Status) $($service.StartType)", 'Disabled Stopped Default Agent Teardown' | Set-Content $record
    Get-Content $record -TotalCount 1
}
```

> [!WARNING]
>
> If it stopped because a record is there, do not go on: run the teardown its message names, then start this setup again.

```text expected-result __unverified__
Running Automatic
```

### 6. Disable the agent

> [!WHY]
>
> The test needs a disabled agent.

> [!CAUTION]
>
> This step and the next disable the agent and then stop it, so `ssh` and `git` can't use your keys until the teardown starts the agent again.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: do not run the rest of the setup, and go straight to the teardown.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt, so approve it.
>
> ```powershell shell-windows
> sshepherd disable --elevate
> ```
>
> ```text expected-result __unverified__
> disabled the SSH agent; it keeps running until `sshepherd stop` stops it
> ```

### 7. Stop the agent

> [!WHY]
>
> The test starts from a stopped, disabled agent.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: go straight to the teardown.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt, so approve it.
>
> ```powershell shell-windows
> sshepherd stop --elevate
> ```
>
> ```text expected-result __unverified__
> stopped the SSH agent; its keys are kept, and come back when it starts
> ```
