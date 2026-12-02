# T01. Stopped Agent Teardown

> [!PURPOSE]
>
> Starts the agent the setup or the test stopped, takes `SSH_AUTH_SOCK` out of the test console in case the test set it, and checks the agent is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Start the agent

> [!WHY]
>
> The setup or the test can stop the agent, and the baseline has it running.

> [!NOTE]
>
> Run this in your test console.
>
> The test never changes the startup type, so this needs no administrator rights.
>
> Starting a running agent does nothing.

```powershell shell-windows
Start-Service ssh-agent
```

> [!NOTE]
>
> If the agent takes a moment to start, PowerShell prints a `WARNING: Waiting for service …` line.

```text expected-result __unverified__
```

### 2. Take SSH_AUTH_SOCK out of this console

> [!WHY]
>
> A test can point `SSH_AUTH_SOCK` at another pipe in this console, and the baseline has it unset.

> [!NOTE]
>
> Run this in your test console.
>
> If the test did not set it, this changes nothing.

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK -ErrorAction SilentlyContinue
"SSH_AUTH_SOCK=$env:SSH_AUTH_SOCK"
```

```text expected-result __unverified__
SSH_AUTH_SOCK=
```

### 3. Confirm the agent is running and starts at boot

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
> Run this teardown again, then [01. Windows SSH Agent](../../00-before-you-start/01-windows-ssh-agent.md) for whatever still differs.

```text expected-result
 Status StartType
 ------ ---------
Running Automatic
```
