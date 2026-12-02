# 07. A Removal Survives A Restart

> [!PURPOSE]
>
> A key removed with `sshepherd keys remove` stays out of the agent after the agent is stopped and started again, as `keys remove`'s output promises.

> [!SETUP]
>
> [S44. Recorded Agent Keys And Added Key RS](../common/setup/S44-recorded-agent-keys-and-added-key-rs.md)

### 1. Remove the test key

> [!WHY]
>
> The Windows agent keeps its keys across restarts, so a removal must be permanent too.

```powershell shell-windows
sshepherd keys remove "$HOME\.ssh\sshepherd-test-rs"
```

> [!EXPECTED]
>
> One line: `removed`, the fingerprint step 3 of the setup printed, then ``sshepherd test rs (ssh-ed25519); it won't come back when the agent restarts``.

### 2. Confirm with Windows that the agent no longer holds it

> [!WHY]
>
> This checks the key left the agent before the restart.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines step 2 of the setup recorded, with no line for the test key's fingerprint or `sshepherd test rs`.

### 3. Stop the agent

> [!WHY]
>
> Stopping and starting the agent is what could bring a removed key back.

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` cannot use your keys until the next step starts it.
>
> If you stop the test before the next step, the teardown starts it again.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and stops nothing, so the agent keeps running: run this step again and approve the prompt.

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
> ```text expected-result __unverified__
> stopped the SSH agent; its keys are kept, and come back when it starts
> ```

### 4. Start the agent

> [!WHY]
>
> This starts the agent again, which needs no administrator rights.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### 5. Confirm with Windows that the removed key stayed out

> [!WHY]
>
> This checks the restart did not bring the key back.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines step 2 of the setup recorded.
>
> Your own keys are back, and there is no line for `sshepherd test rs`.

### 6. Confirm keys list shows the key file only

> [!WHY]
>
> This checks sshepherd also sees the key as not in the agent.

> [!NOTE]
>
> `2>$null` hides the note `keys list` adds on standard error when the agent holds no keys, which happens here if the setup recorded `The agent has no identities.`.

```powershell shell-windows
sshepherd keys list 2>$null | Select-String 'sshepherd-test-rs'
```

> [!EXPECTED]
>
> One line: `not in agent`, two spaces, the fingerprint step 3 of the setup printed, `sshepherd test rs (ssh-ed25519)`, two spaces, and the path of `sshepherd-test-rs` in your `.ssh` folder.

> [!TEARDOWN]
>
> [T39. Recorded Agent Keys And Added Key RS](../common/teardown/T39-recorded-agent-keys-and-added-key-rs.md)

> [!NEXT]
>
> [08. Remove Every Key](08-remove-every-key.md)
