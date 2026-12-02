# S51. Disabled Stopped Agent And Free Name D Setup

> [!PURPOSE]
>
> Checks that no `sshepherd-test-d` key is there, then disables the agent and stops it, so a test starts from a stopped, disabled agent.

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

### 2. Check no sshepherd-test-d key is there

> [!WHY]
>
> Step 8 of the test checks that `keys add-new` made nothing.

> [!NOTE]
>
> This changes nothing, and stops with an error if a file of the key is there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-d"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    'no sshepherd-test-d files'
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-d` is there, run whichever of these teardowns belongs to the test that left it, then start this setup again: [T46. Disabled Stopped Agent And Free Name D Teardown](../teardown/T46-disabled-stopped-agent-and-free-name-d.md), [T32. Recorded Agent Keys And Free Name D Teardown](../teardown/T32-recorded-agent-keys-and-free-name-d.md) or [T45. Stopped Agent And Free Name D Teardown](../teardown/T45-stopped-agent-and-free-name-d.md).

```text expected-result __unverified__
no sshepherd-test-d files
```

### 3. Disable the agent

> [!WHY]
>
> The test starts from a stopped, disabled agent.

> [!CAUTION]
>
> This step and the next disable and stop the agent, so `ssh` and `git` can't use your keys until the teardown puts the agent back.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined` and changes nothing: run this step again, and approve the prompt.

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

### 4. Stop the agent

> [!WHY]
>
> A disabled agent keeps running until it is stopped, and the test needs it stopped.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined` and stops nothing: run this step again, and approve the prompt.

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
