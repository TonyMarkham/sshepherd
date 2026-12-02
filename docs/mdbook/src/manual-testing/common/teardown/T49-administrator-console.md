# T49. Administrator Console Teardown

> [!PURPOSE]
>
> Closes the administrator console the setup had you open, and checks the agent is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Close the administrator console

> [!WHY]
>
> The tests after this one run in your ordinary test console, not one with administrator rights.

> [!EXPECTED]
>
> The administrator console closes, and your ordinary test console is the one left open.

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
