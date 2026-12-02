# T53. Unset SSH_AUTH_SOCK And Free Test Pipe Teardown

> [!PURPOSE]
>
> Takes `SSH_AUTH_SOCK` out of this console again, and checks the agent is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Take SSH_AUTH_SOCK out of this console

> [!WHY]
>
> The test pointed `SSH_AUTH_SOCK` at a pipe nobody serves.

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK -ErrorAction SilentlyContinue
"SSH_AUTH_SOCK=$env:SSH_AUTH_SOCK"
```

```text expected-result __unverified__
SSH_AUTH_SOCK=
```

### 2. Confirm the agent is running and starts at boot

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

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```
