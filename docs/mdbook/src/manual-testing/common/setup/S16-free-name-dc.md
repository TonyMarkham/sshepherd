# S16. Free Name DC Setup

> [!PURPOSE]
>
> Checks the names of the test key `sshepherd-test-dc` are free in your `.ssh` folder.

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
> The test makes `sshepherd-test-dc`, and must never write over a key of that name.

> [!NOTE]
>
> This changes nothing, and stops with an error if a file of the test key `sshepherd-test-dc` is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-dc"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    "$key is free"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-dc` is there, run the [T13. Free Name DC Teardown](../teardown/T13-free-name-dc.md), then run this step again.

> [!EXPECTED]
>
> One line: the path of `sshepherd-test-dc` in your `.ssh` folder, then `is free`.
