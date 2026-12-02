# 02. Report A Disabled Agent

> [!PURPOSE]
>
> `sshepherd status`, for a stopped agent that is disabled, reports its state and startup type and gives `sshepherd enable --elevate`, the command that makes it usable, as the next step.

> [!SETUP]
>
> [Disabled Stopped Default Agent](../common/setup/disabled-stopped-default-agent.md)

### 1. Run status

> [!WHY]
>
> This checks what `status` reports for a stopped, disabled agent.

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> There is no `ssh uses:` line, because nothing answers on the pipe while the agent is stopped.
>
> The definition of `status` gives no wording for "`ssh` has no agent", which `MANUAL_TEST_win.md` lists as an open question, so this test follows the code and `PLAN_win.md`: no `ssh uses:` line at all.

```text expected-result __unverified__
stopped (disabled)
next: run `sshepherd enable --elevate`
```

### 2. Check both lines are on standard output

> [!WHY]
>
> Both lines are results, so both should still show with standard error hidden.

```powershell shell-windows
sshepherd status 2>$null
```

```text expected-result __unverified__
stopped (disabled)
next: run `sshepherd enable --elevate`
```

### 3. Confirm the state and startup type with Windows

> [!WHY]
>
> This checks that the state and startup type in step 1 match what Windows reports.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Stopped  Disabled
```

> [!TEARDOWN]
>
> [Disabled Stopped Default Agent](../common/teardown/disabled-stopped-default-agent.md)

> [!NEXT]
>
> [03. Disable When Already Disabled](03-disable-when-already-disabled.md)
