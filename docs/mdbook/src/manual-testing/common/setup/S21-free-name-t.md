# S21. Free Name T Setup

> [!PURPOSE]
>
> Checks the names of the test key `sshepherd-test-t` are free in your `.ssh` folder.

### 1. Let this console run the build as sshepherd

> [!WHY]
>
> The test types `sshepherd`, which a new console does not know.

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
> A failure could make `sshepherd-test-t`, and the teardown deletes only what the test could have made.

> [!NOTE]
>
> This changes nothing, and stops with an error if a file of the test key `sshepherd-test-t` is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-t"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    "$key is free"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-t` is there, run whichever of these teardowns belongs to the test that left it, then run this step again: [T18. Free Name T Teardown](../teardown/T18-free-name-t.md) or [T28. Recorded Agent Keys And Key T Teardown](../teardown/T28-recorded-agent-keys-and-key-t.md).

> [!EXPECTED]
>
> One line: the path of `sshepherd-test-t` in your `.ssh` folder, then `is free`.
