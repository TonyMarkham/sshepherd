# S18. Stopped Agent And Free Name S Setup

> [!PURPOSE]
>
> Checks the test key's names are free, then stops the agent, so a test can make a key while the agent is stopped.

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

### 2. Check the test key's names are free

> [!WHY]
>
> The test makes `sshepherd-test-s`, and must never write over a key of that name.

> [!NOTE]
>
> This changes nothing, and stops with an error if a file of the test key `sshepherd-test-s` is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-s"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    "$key is free"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-s` is there, run whichever of these teardowns belongs to the test that left it, then run this step again: [T23. Recorded Agent Keys And Key S Teardown](../teardown/T23-recorded-agent-keys-and-key-s.md) or [T15. Stopped Agent And Free Name S Teardown](../teardown/T15-stopped-agent-and-free-name-s.md).

> [!EXPECTED]
>
> One line: the path of `sshepherd-test-s` in your `.ssh` folder, then `is free`.

### 3. Stop the agent

> [!WHY]
>
> The test makes a key while the agent is stopped.

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` can't use your keys until the teardown starts the agent again.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: do not run the rest of the setup, and go straight to the teardown.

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
