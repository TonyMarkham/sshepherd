# T51. Pageant Not Running Teardown

> [!PURPOSE]
>
> Quits the Pageant the test started, and checks Pageant and its pipe are gone and the agent is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Quit Pageant

> [!WHY]
>
> The baseline has no Pageant running, so a Pageant running now is the one the test started.

> [!CAUTION]
>
> This quits every running Pageant, including one you started yourself after [01. Windows SSH Agent](../../00-before-you-start/01-windows-ssh-agent.md) checked none was running.
>
> The keys loaded in a Pageant you started are gone with it, and you load them again when you next start it.

> [!NOTE]
>
> Run this in your test console.
>
> If Pageant is not running, this does nothing.

```powershell shell-windows
Get-Process pageant -ErrorAction SilentlyContinue | Stop-Process
```

```text expected-result __unverified__
```

### 2. Confirm Pageant is not running

> [!WHY]
>
> This checks step 1 quit it.

```powershell shell-windows
Get-Process pageant -ErrorAction SilentlyContinue
```

```text expected-result __unverified__
```

### 3. Confirm Pageant's pipe is gone

> [!WHY]
>
> Pageant's pipe goes when Pageant quits.

```powershell shell-windows
Get-ChildItem \\.\pipe\ | Where-Object Name -like 'pageant*'
```

```text expected-result __unverified__
```

### 4. Confirm the agent is running and starts at boot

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
