# S07. Keys L, M And O Setup

> [!PURPOSE]
>
> Records the keys the agent holds, then makes three test keys and adds two of them to the agent, so `keys list` has a key file the agent does not hold, one it holds, and a key it holds with no file in `.ssh`.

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

### 2. Record the keys the agent holds

> [!WHY]
>
> The teardown checks the agent against this list once the test keys are out.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or `The agent has no identities.`
>
> Keep the output: the teardown checks the agent against it.

### 3. Make the three test keys

> [!WHY]
>
> The test needs a key file the agent does not hold, one it holds, and a key the agent holds with no file in `.ssh`.

> [!NOTE]
>
> This makes three test keys with no passphrase, using Windows' own `ssh-keygen`: `sshepherd-test-l` in `.ssh`, which is not added to the agent; `sshepherd-test-m` in `.ssh`, which is added; and `sshepherd-test-o` in your temporary folder, which is added.
>
> It stops with an error, and makes nothing, if a file of any of those names is already there.

```powershell shell-windows
& {
    $keygen = "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe"
    $sshAdd = "$env:SystemRoot\System32\OpenSSH\ssh-add.exe"
    $keys = "$HOME\.ssh\sshepherd-test-l", "$HOME\.ssh\sshepherd-test-m", "$env:TEMP\sshepherd-test-o"
    foreach ($key in $keys) {
        if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    }
    foreach ($key in $keys) {
        $name = (Split-Path $key -Leaf) -replace '^sshepherd-test-', 'sshepherd test '
        & $keygen -q -t ed25519 -f $key -N '' -C $name
    }
    & $sshAdd "$HOME\.ssh\sshepherd-test-m" "$env:TEMP\sshepherd-test-o"
    foreach ($key in $keys) { & $keygen -lf "$key.pub" }
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-l` or `sshepherd-test-m` or `sshepherd-test-o` is there, run the [T04. Keys L, M And O Teardown](../teardown/T04-keys-l-m-and-o.md), then run this step again.

> [!EXPECTED]
>
> Five lines.
>
> The first two are `Identity added:`, the path of the key and its comment in brackets: `sshepherd-test-m` in your `.ssh` folder with `(sshepherd test m)`, then `sshepherd-test-o` in your temporary folder with `(sshepherd test o)`.
>
> The last three are `256`, a fingerprint starting `SHA256:`, the comment and `(ED25519)`, for `sshepherd test l`, `sshepherd test m` and `sshepherd test o` in that order.
>
> The fingerprints are different for every new key: note them, because the test looks for them.
