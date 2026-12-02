# 03. Turn Autostart On

> [!PURPOSE]
>
> `sshepherd autostart on --elevate`, on an agent that starts only when asked, makes it start by itself at boot and says so.

> [!SETUP]
>
> [S06. Manual Agent](../common/setup/S06-manual-agent.md)

### 1. Turn autostart on

> [!WHY]
>
> This checks what `autostart on` does to an agent that starts only when asked, and what it says.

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
> sshepherd autostart on --elevate
> ```
>
> ```text expected-result __unverified__
> turned autostart on: the SSH agent now starts by itself
> ```

### 2. Check what status reports

> [!WHY]
>
> This checks that `status` shows startup type automatic.

> [!NOTE]
>
> Only the first line of `status` matters here.

```powershell shell-windows
@(sshepherd status)[0]
```

```text expected-result __unverified__
running (automatic) at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm with Windows

> [!WHY]
>
> This checks that Windows shows startup type Automatic.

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
> [T03. Startup Type](../common/teardown/T03-startup-type.md)

> [!NEXT]
>
> [04. Autostart Already On](04-autostart-already-on.md)
