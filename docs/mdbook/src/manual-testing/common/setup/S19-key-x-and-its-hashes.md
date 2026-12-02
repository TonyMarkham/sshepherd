# S19. Key X And Its Hashes Setup

> [!PURPOSE]
>
> Makes the test key `sshepherd-test-x`, and records a hash of each of its files, so a test can show they are not written over.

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

### 2. Make the test key and record its hashes

> [!WHY]
>
> The test checks the key's files against these hashes after trying to make a key of the same name.

> [!NOTE]
>
> This makes `sshepherd-test-x` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`.
>
> It stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-x"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test x'
    Get-FileHash $key, "$key.pub" | Select-Object Hash, Path
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-x` is there, run the [T16. Key X And Its Hashes Teardown](../teardown/T16-key-x-and-its-hashes.md), then run this step again.

> [!EXPECTED]
>
> A table with the headings `Hash` and `Path`, and two rows: a 64-character hash, then the path of `sshepherd-test-x` in your `.ssh` folder, and a hash, then the path of `sshepherd-test-x.pub` there.
>
> The hashes are different for every new key: keep them, because the test compares them.
