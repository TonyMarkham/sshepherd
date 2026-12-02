# T54. Stopped Disabled Agent And App Agent Teardown

> [!PURPOSE]
>
> Has you turn off the app's SSH agent, checks the pipe is free, then makes the Windows agent start at boot, starts it, and checks it is back at the baseline.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Turn off the app's SSH agent

> [!WHY]
>
> The pipe must be free before the Windows agent starts again.

> [!NOTE]
>
> Turn it off by the app's own instructions.

> [!EXPECTED]
>
> The app's SSH agent setting is off; step 3 checks the pipe is free.

### 2. Check whether the Windows agent is stopped

> [!WHY]
>
> Step 3 applies only while the Windows agent is stopped.

> [!NOTE]
>
> Run this in the ordinary test console.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!NOTE]
>
> This is the state the setup left.
>
> If the setup stopped before `stop` took effect, the table shows `Running Automatic`; if it stopped before `disable` took effect, `Stopped Automatic`.

```text expected-result __unverified__
 Status StartType
 ------ ---------
Stopped  Disabled
```

### 3. Only if Status shows Stopped: confirm the pipe is gone

> [!WHY]
>
> Any other Status means the Windows agent serves the pipe, so there is nothing to check.

```powershell shell-windows
Test-Path \\.\pipe\openssh-ssh-agent
```

> [!WARNING]
>
> If it prints `True`, the app still serves the pipe: turn its SSH agent off, and check again.
>
> Do not go on until it prints `False`.

```text expected-result __unverified__
False
```

### 4. Make the agent start at boot, and start it

> [!WHY]
>
> The setup or the test can change the agent's startup type and stop it, and the baseline has it running and starting at boot.

> [!NOTE]
>
> Setting a startup type the agent already has, or starting a running agent, does nothing.

> [!WARNING]
>
> In an ordinary console the service commands fail, such as `Set-Service` with `Access is denied`, and nothing is put back.
>
> If you decline the UAC prompt, nothing is put back, so do not run any other test until you have run this in a console opened with **Run as administrator**.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Open a PowerShell 7 console with **Run as administrator**, approve the UAC prompt, and run this there.
> >
> > It does not use `sshepherd`, so that console needs no alias.
>
> ```powershell shell-windows
> Set-Service ssh-agent -StartupType Automatic
> Start-Service ssh-agent
> ```
>
> > [!NOTE]
> >
> > If the agent takes a moment to start, PowerShell prints a `WARNING: Waiting for service …` line.
>
> ```text expected-result __unverified__
> ```

### 5. Close the administrator console

> [!WHY]
>
> The tests run in your ordinary test console, not one with administrator rights.

> [!EXPECTED]
>
> The administrator console closes, and your test console is the one left open.

### 6. Confirm the agent is running and starts at boot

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
> Run this teardown again, then [01. Windows SSH Agent](../../00-before-you-start/01-windows-ssh-agent.md) or [04. 1Password Or Bitwarden](../../00-before-you-start/04-one-password-or-bitwarden.md) for whatever still differs.

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```
