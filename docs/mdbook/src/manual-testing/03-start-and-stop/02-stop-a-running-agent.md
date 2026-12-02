# 02. Stop A Running Agent

> [!PURPOSE]
>
> `sshepherd stop --elevate` stops a running agent, waits until it has stopped, and says that its keys are kept for when it starts again.

> [!SETUP]
>
> [Recorded Default Agent](../common/setup/recorded-default-agent.md)

### 1. Stop the agent

> [!WHY]
>
> This checks that `stop` stops the agent and says what happens to its keys.

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` cannot use your keys until it starts again.
>
> The teardown starts it.

> [!WARNING]
>
> If you decline the UAC prompt, or press No, sshepherd prints `the administrator prompt was declined`, with a code location in square brackets, and the agent keeps running: stop the test there, and run the teardown.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt, so approve it.
>
> ```powershell shell-windows
> sshepherd stop --elevate
> ```
>
> > [!NOTE]
> >
> > The line below appears in this console, not in a new window.
>
> ```text expected-result
> stopped the SSH agent; its keys are kept, and come back when it starts
> ```

### 2. Check what status reports

> [!WHY]
>
> This checks that `status` reports the agent stopped, with the step that starts it.

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> There is no `ssh uses:` line, because nothing answers on the pipe while the agent is stopped.
>
> The definition of `status` in PLAN.md gives no wording for `ssh` having no agent, so this box follows the code.

```text expected-result
stopped (automatic)
next: run `sshepherd start`
```

### 3. Confirm with Windows that the agent is stopped

> [!WHY]
>
> This checks that Windows agrees the agent stopped, and that its startup type did not change.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> Stopping the agent did not change how it starts.

```text expected-result

 Status StartType
 ------ ---------
Stopped Automatic

```

### 4. Confirm with Windows that the pipe is gone

> [!WHY]
>
> This checks that the stopped agent no longer serves its pipe.

```powershell shell-windows
Test-Path \\.\pipe\openssh-ssh-agent
```

```text expected-result
False
```

> [!TEARDOWN]
>
> [Recorded Default Agent](../common/teardown/recorded-default-agent.md)

> [!NEXT]
>
> [03. Stop When Already Stopped](03-stop-when-already-stopped.md)
