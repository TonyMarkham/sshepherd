# Key X And Its Hashes Setup

> [!PURPOSE]
>
> Checks the console, makes the test key `sshepherd-test-x`, and records a hash of each of its files, so a test can show they are not written over.

### 1. Check your .ssh folder exists

> [!WHY]
>
> `keys generate` makes its key files in your `.ssh` folder, and making a missing `.ssh` folder is not tested here.

```powershell shell-windows
Test-Path "$HOME\.ssh"
```

```text expected-result __unverified__
True
```

### 2. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> Windows' `ssh-add`, which this setup and its teardown run, talks to the Windows agent only while `SSH_AUTH_SOCK` is not set.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 3. Make the test key and record its hashes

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
> If it stopped because `sshepherd-test-x` is there, run the [Key X And Its Hashes Teardown](../teardown/key-x-and-its-hashes.md), then run this step again.

> [!EXPECTED]
>
> A table with the headings `Hash` and `Path`, and two rows: a 64-character hash, then the path of `sshepherd-test-x` in your `.ssh` folder, and a hash, then the path of `sshepherd-test-x.pub` there.
>
> The hashes are different for every new key: keep them, because the test compares them.
