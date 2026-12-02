# 04. Enable Leaves Autostart Alone

> [!PURPOSE]
>
> `sshepherd enable --elevate`, on a stopped, disabled agent, only lets it start, without starting it or making it start at boot, and says that `sshepherd start` starts it.

> [!SETUP]
>
> [Disabled Stopped Default Agent](../common/setup/disabled-stopped-default-agent.md)

### 1. Enable the agent

> [!WHY]
>
> This checks what `enable` does to a disabled agent, and what it says.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: stop the test there and go straight to the teardown.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt, so approve it.
>
> ```powershell shell-windows
> sshepherd enable --elevate
> ```
>
> ```text expected-result __unverified__
> enabled the SSH agent; `sshepherd start` starts it
> ```

### 2. Check what status reports

> [!WHY]
>
> This checks that `enable` neither started the agent nor turned autostart on.

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> There is no `ssh uses:` line, because nothing answers on the pipe while the agent is stopped.
>
> `stopped (manual)` shows that `enable` neither started the agent nor turned autostart on.
>
> The definition of `status` gives no wording for "`ssh` has no agent", which `MANUAL_TEST_win.md` lists as an open question, so this test follows the code and `PLAN_win.md`: no `ssh uses:` line at all.

```text expected-result __unverified__
stopped (manual)
next: run `sshepherd start`
```

### 3. Confirm with Windows

> [!WHY]
>
> This checks that Windows shows the agent stopped with startup type Manual.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Stopped    Manual
```

> [!TEARDOWN]
>
> [Disabled Stopped Default Agent](../common/teardown/disabled-stopped-default-agent.md)

> [!NEXT]
>
> [05. Enable When Already Enabled](05-enable-when-already-enabled.md)
