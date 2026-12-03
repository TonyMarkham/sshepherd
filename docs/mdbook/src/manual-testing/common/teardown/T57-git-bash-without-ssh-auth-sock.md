# T57. Git Bash Without SSH_AUTH_SOCK Teardown

> [!PURPOSE]
>
> Closes the Git Bash window the setup opened, and checks the agent is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Close the Git Bash window

> [!WHY]
>
> The setup took `SSH_AUTH_SOCK` out of that window only, so closing it undoes the change.

> [!EXPECTED]
>
> The Git Bash window closes, and your PowerShell test console is the one left open.

### 2. Confirm the agent is running and starts at boot

> [!WHY]
>
> This checks that the agent is back at the baseline: running, and starting at boot.

> [!NOTE]
>
> Run this in your PowerShell test console.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!WARNING]
>
> If this differs from its expected result, the machine is not back at the baseline: do not start the next test.
>
> Run [01. Windows SSH Agent](../../00-before-you-start/01-windows-ssh-agent.md) for whatever differs.

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```
