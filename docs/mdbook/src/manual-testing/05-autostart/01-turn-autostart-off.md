# 01. Turn Autostart Off

> [!PURPOSE]
>
> `sshepherd autostart off --elevate`, on an agent that starts at boot, makes it start only when asked, says so, and leaves the running agent running.

> [!SETUP]
>
> [Recorded Agent](../common/setup/recorded-agent.md)

### 1. Turn autostart off

> [!WHY]
>
> This checks what `autostart off` does to an agent that starts at boot, and what it says.

> [!CAUTION]
>
> This stops the agent from starting by itself at the next boot.
>
> The teardown puts its startup type back.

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
> sshepherd autostart off --elevate
> ```
>
> ```text expected-result __unverified__
> turned autostart off: the SSH agent now starts only when asked
> ```

### 2. Check what status reports

> [!WHY]
>
> This checks that `status` shows the agent still running, now with startup type manual.

> [!NOTE]
>
> Only the first line of `status` matters here.

```powershell shell-windows
@(sshepherd status)[0]
```

```text expected-result __unverified__
running (manual) at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm with Windows

> [!WHY]
>
> This checks that Windows shows the agent running with startup type Manual.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running    Manual
```

> [!TEARDOWN]
>
> [Recorded Agent](../common/teardown/recorded-agent.md)

> [!NEXT]
>
> [02. Autostart Already Off](02-autostart-already-off.md)
