# S17. Free Name R Setup

> [!PURPOSE]
>
> Checks the names of the test key `sshepherd-test-r` are free both in your temporary folder, where the test puts it, and in `.ssh`, where it must not go.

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
> The test makes `sshepherd-test-r` in your temporary folder and checks it is not in `.ssh`, so neither may already be there.

> [!NOTE]
>
> This changes nothing, and stops with an error if any of those files is already there.

```powershell shell-windows
& {
    foreach ($key in "$env:TEMP\sshepherd-test-r", "$HOME\.ssh\sshepherd-test-r") {
        if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    }
    "$env:TEMP\sshepherd-test-r is free"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-r` is there, run whichever of these teardowns belongs to the test that left it, then run this step again: [T14. Free Name R Teardown](../teardown/T14-free-name-r.md) or [T29. Recorded Agent Keys And Added Key R Teardown](../teardown/T29-recorded-agent-keys-and-added-key-r.md).

> [!EXPECTED]
>
> One line: the path of `sshepherd-test-r` in your temporary folder, then `is free`.
