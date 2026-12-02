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

> [!EXPECTED]
>
> One row for each key file in your `.ssh` folder and each key the agent holds.
>
> Among them is the test key's row: `in agent`, six spaces, the fingerprint step 4 of the setup printed, `sshepherd test v (ssh-ed25519)`, two spaces, and the path of `sshepherd-test-v` in your `.ssh` folder.

### 2. List the keys with elevate

> [!WHY]
>
> `keys list` reads both your `.ssh` folder and the agent, so it shows whose they are.

> [!WARNING]
>
> If you decline the UAC prompt, sshepherd prints `the administrator prompt was declined` instead of the rows: run this step again, and approve the prompt.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt, so approve it.
>
> ```powershell shell-windows
> sshepherd keys list --elevate
> ```
>
> > [!EXPECTED]
> >
> > Exactly the rows step 1 printed, in the same order, with the same files under your own `.ssh` folder, and the test key still `in agent`.
> >
> > No `could not find your home folder` message appears.

> [!TEARDOWN]
>
> [T48. Ordinary Console, Recorded Agent Keys And Added Key V](../common/teardown/T48-ordinary-console-recorded-agent-keys-and-added-key-v.md)

> [!NEXT]
>
> [05. No Prompt When Already An Administrator](05-no-prompt-when-already-admin.md)
