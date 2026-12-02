# 01. Disable A Running Agent

> [!PURPOSE]
>
> `sshepherd disable --elevate`, on a running agent, stops it from starting but leaves it running with every key it holds, and says that `sshepherd stop` stops it.

> [!SETUP]
>
> [S03. Recorded Agent Keys And Added Key G](../common/setup/S03-recorded-agent-keys-and-added-key-g.md)

### 1. Disable the running agent

> [!WHY]
>
> This checks what `disable` says about a running agent.

> [!CAUTION]
>
> This stops the agent from starting, so once it stops it cannot start again until it is enabled.
>
> It keeps running, so `ssh` and `git` can still use your keys, but if it stops before the teardown, they can't until the teardown starts it again.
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
> sshepherd disable --elevate
> ```
>
> ```text expected-result __unverified__
> disabled the SSH agent; it keeps running until `sshepherd stop` stops it
> ```

### 2. Check what status reports

> [!WHY]
>
> This checks that `status` reports the agent running but disabled, with no next step.

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> There is no `next:` line, because a running agent can still be used.

```text expected-result __unverified__
running (disabled) at \\.\pipe\openssh-ssh-agent
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm with Windows that the agent runs but is disabled

> [!WHY]
>
> This checks that Windows agrees the agent is still running and now disabled.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running  Disabled
```

### 4. Confirm with Windows that the agent still holds the test key

> [!WHY]
>
> This checks that disabling the agent kept the keys it holds.

> [!NOTE]
>
> This lists the keys the agent holds with Windows' own `ssh-add`, keeping only the test key's line.

```powershell shell-windows
(& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l) -match 'sshepherd test g'
```

> [!EXPECTED]
>
> One line: `256`, the fingerprint you noted in step 4 of the setup, `sshepherd test g` and `(ED25519)`.

> [!TEARDOWN]
>
> [T02. Recorded Agent Keys And Added Key G](../common/teardown/T02-recorded-agent-keys-and-added-key-g.md)

> [!NEXT]
>
> [02. Report A Disabled Agent](02-report-a-disabled-agent.md)
