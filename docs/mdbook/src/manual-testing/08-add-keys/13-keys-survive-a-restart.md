# 13. Keys Survive A Restart

> [!PURPOSE]
>
> The agent keeps a key it was given until `keys remove` removes it, as `keys add` and `stop` both promise on Windows, so the key is still there after the agent stops and starts again.

> [!SETUP]
>
> [S34. Recorded Agent Keys And Added Key R](../common/setup/S34-recorded-agent-keys-and-added-key-r.md)

### 1. Record the keys the agent holds before the restart

> [!WHY]
>
> Step 5 compares the agent's keys after the restart with these.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result
256 SHA256:JyIRM+KeQJTfLEc8kzkzuFdRA7a+qUmjJY8gs55mjbY sshepherd test r (ED25519)
```

### 2. Stop the agent

> [!WHY]
>
> The test restarts the agent to check it keeps its keys.

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` cannot use your keys until step 3 starts it again.
>
> If you stop the test before step 3, the teardown starts it again.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and the agent keeps running: run this step again and approve the prompt, or, to stop the test here, go straight to the teardown.

> [!NOTE]
>
> Run this in your test console: `--elevate` shows a UAC prompt, so approve it.

```powershell shell-windows
sshepherd stop --elevate
```

```text expected-result
stopped the SSH agent; its keys are kept, and come back when it starts
```

### 3. Start the agent

> [!WHY]
>
> The agent should come back with the keys it held.

> [!NOTE]
>
> Starting the service needs no administrator rights.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### 4. Check keys list shows the test key in the agent

> [!WHY]
>
> This checks sshepherd sees the test key in the restarted agent.

```powershell shell-windows
sshepherd keys list | Select-String 'sshepherd-test-r$'
```

> [!NOTE]
>
> `Select-String` filters only standard output, so if one of your own `.pub` files cannot be read, a `skipped …` line for it shows too.

```text expected-result
in agent      SHA256:JyIRM+KeQJTfLEc8kzkzuFdRA7a+qUmjJY8gs55mjbY sshepherd test r (ssh-ed25519)  C:\Users\tony\.ssh\sshepherd-test-r
```

### 5. Confirm with Windows that the agent holds the same keys

> [!WHY]
>
> This checks the agent kept every key across the restart.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result
256 SHA256:JyIRM+KeQJTfLEc8kzkzuFdRA7a+qUmjJY8gs55mjbY sshepherd test r (ED25519)
```

> [!TEARDOWN]
>
> [T29. Recorded Agent Keys And Added Key R](../common/teardown/T29-recorded-agent-keys-and-added-key-r.md)

> [!NEXT]
>
> [09. Add A New Key](../09-add-new-key/README.md)
