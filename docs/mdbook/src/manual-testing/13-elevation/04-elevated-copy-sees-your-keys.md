# 04. The Elevated Copy Sees Your Keys

> [!PURPOSE]
>
> A command run with `--elevate` works with your own keys: the elevated copy runs as you, so it reads your `.ssh` folder and the agent gives it the keys you added, not another account's.

> [!SETUP]
>
> [S53. Ordinary Console, Recorded Agent Keys And Added Key V](../common/setup/S53-ordinary-console-recorded-agent-keys-and-added-key-v.md)

### 1. List the keys without elevate

> [!WHY]
>
> Step 2 is checked against this listing, so keep its output.

```powershell shell-windows
sshepherd keys list
```

```text expected-result
in agent      SHA256:rm1e75uSz5hVHyie2yxWjfh7PvWjgthVwU9pVwdzlmA sshepherd test v (ssh-ed25519)  C:\Users\tony\.ssh\sshepherd-test-v
```

### 2. List the keys with elevate

> [!WHY]
>
> `keys list` reads both your `.ssh` folder and the agent, so it shows whose they are.

> [!WARNING]
>
> If you decline the UAC prompt, sshepherd prints `the administrator prompt was declined` instead of the rows: run this step again, and approve the prompt.

> [!NOTE]
>
> Run this in your test console: `--elevate` shows a UAC prompt, so approve it.

```powershell shell-windows
sshepherd keys list --elevate
```

```text expected-result
in agent      SHA256:rm1e75uSz5hVHyie2yxWjfh7PvWjgthVwU9pVwdzlmA sshepherd test v (ssh-ed25519)  C:\Users\tony\.ssh\sshepherd-test-v
```

> [!TEARDOWN]
>
> [T48. Ordinary Console, Recorded Agent Keys And Added Key V](../common/teardown/T48-ordinary-console-recorded-agent-keys-and-added-key-v.md)

> [!NEXT]
>
> [05. No Prompt When Already An Administrator](05-no-prompt-when-already-admin.md)
