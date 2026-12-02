# S06. Manual Agent Setup

> [!PURPOSE]
>
> Turns autostart off, so a test starts from an agent that starts only when asked.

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

### 2. Turn autostart off

> [!WHY]
>
> The test starts from an agent that starts only when asked.

> [!CAUTION]
>
> The next command stops the agent from starting by itself at the next boot.
>
> The teardown puts its startup type back.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: do not go on, and go straight to the teardown.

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
