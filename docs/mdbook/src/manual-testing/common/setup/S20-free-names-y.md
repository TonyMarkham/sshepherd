# S20. Free Names Y Setup

> [!PURPOSE]
>
> Checks that no file a `sshepherd-test-y` key could make is in your `.ssh` folder yet.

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
> A failure could make a key under either name, and the teardown deletes only what the test could have made.

> [!NOTE]
>
> This checks that neither the private key and `.pub` the name points at, nor a key wrongly named after the `.pub`, is there.
>
> It changes nothing, and stops with an error if one is already there.

```powershell shell-windows
& {
    foreach ($file in "sshepherd-test-y", "sshepherd-test-y.pub", "sshepherd-test-y.pub.pub") {
        if (Test-Path "$HOME\.ssh\$file") { throw "$HOME\.ssh\$file is left from an earlier test; run that test's teardown first" }
    }
    "the sshepherd-test-y names are free"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-y` is there, run the [T17. Free Names Y Teardown](../teardown/T17-free-names-y.md), then run this step again.

```text expected-result __unverified__
the sshepherd-test-y names are free
```
