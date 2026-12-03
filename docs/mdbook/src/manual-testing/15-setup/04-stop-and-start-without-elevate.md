# 04. Stop And Start Without Elevate

> [!PURPOSE]
>
> After `sshepherd setup --elevate`, `sshepherd stop` and `sshepherd start` work from an ordinary console without `--elevate`.

> [!SETUP]
>
> [S60. Recorded Service Settings And Setup Done](../common/setup/S60-recorded-service-settings-and-setup-done.md)

### 1. Stop the agent without elevate

> [!WHY]
>
> Without `setup`, `stop` needs administrator rights, as [01. Refuse Without Elevate](../13-elevation/01-refuse-without-elevate.md) shows.

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` can't use your keys until step 2 starts it again.

```powershell shell-windows
sshepherd stop
```

> [!NOTE]
>
> No UAC prompt appears.

```text expected-result __unverified__
stopped the SSH agent; its keys are kept, and come back when it starts
```

### 2. Start the agent without elevate

> [!WHY]
>
> This checks the agent can be started again from the same ordinary console.

```powershell shell-windows
sshepherd start
```

> [!NOTE]
>
> No UAC prompt appears.

```text expected-result __unverified__
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm with Windows that the agent is running

> [!WHY]
>
> This checks the agent ends running, as it started.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```

> [!TEARDOWN]
>
> [T55. Recorded Service Settings](../common/teardown/T55-recorded-service-settings.md)

> [!NEXT]
>
> [05. Setup Again Changes Nothing](05-setup-again-changes-nothing.md)
