# S02. Stopped Agent Setup

> [!PURPOSE]
>
> Stops the agent, so a test starts from a stopped agent.

### 1. Let this console run the build as sshepherd

> [!WHY]
>
> The rest of this setup and the test type `sshepherd`, which a new console does not know.

> [!NOTE]
>
> Run this at the root of the sshepherd repository, the folder you built in [00. Before You Start](../../00-before-you-start/00-before-you-start.md).

```powershell shell-windows
Set-Alias sshepherd (Resolve-Path .\target\release\sshepherd.exe)
```

> [!WARNING]
>
> If it prints an error, this console is not at the root of the repository: change to it, then run this step again.

```text expected-result __unverified__
```

### 2. Stop the agent

> [!WHY]
>
> The test starts from a stopped agent.

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` can't use your keys until the teardown starts the agent again.

> [!WARNING]
>
> If you decline the UAC prompt, or press **No**, sshepherd prints `the administrator prompt was declined`, with a code location in square brackets, and the agent keeps running: do not go on with the test, and run its teardown.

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
> ```text expected-result
> stopped the SSH agent; its keys are kept, and come back when it starts
> ```
