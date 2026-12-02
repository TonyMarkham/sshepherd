# S08. Key K And A Damaged Key File Setup

> [!PURPOSE]
>
> Makes a good test key and a `.pub` file that is not a public key, both in your `.ssh` folder.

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

### 2. Make a good test key and a damaged key file

> [!WHY]
>
> The test needs a `.pub` file that is not a key beside one that is.

> [!NOTE]
>
> This makes `sshepherd-test-k`, with no passphrase, using Windows' own `ssh-keygen`, and `sshepherd-test-bad.pub`, which holds the words `not a key`.
>
> It stops with an error, and makes nothing, if a file of any of those names is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-k"
    $bad = "$HOME\.ssh\sshepherd-test-bad.pub"
    foreach ($file in $key, "$key.pub", $bad, "$HOME\.ssh\sshepherd-test-bad") {
        if (Test-Path $file) { throw "$file is left from an earlier test; run that test's teardown first" }
    }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test k'
    Set-Content $bad 'not a key'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-k` or `sshepherd-test-bad` is there, run the [T05. Key K And A Damaged Key File Teardown](../teardown/T05-key-k-and-a-damaged-key-file.md), then run this step again.

> [!EXPECTED]
>
> One line: `256`, the new key's fingerprint starting `SHA256:`, `sshepherd test k` and `(ED25519)`.
>
> The fingerprint is different for every new key: note it, because the test looks for it.
