# S40. Recorded Agent Keys And Added Key RK Setup

> [!PURPOSE]
>
> Records the keys the agent holds, and makes the test key `sshepherd-test-rk` and adds it to the agent.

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
> The test, and the teardown, check the agent against this list.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or `The agent has no identities.`
>
> Keep the output: it is checked against later.

### 3. Make the test key and add it to the agent

> [!WHY]
>
> The test removes this key by its private key file, then by its `.pub` file.

> [!NOTE]
>
> This makes `sshepherd-test-rk` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`, then adds it to the agent with Windows' own `ssh-add`.
>
> It stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rk"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test rk'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-rk` is there, run the [T35. Recorded Agent Keys And Added Key RK Teardown](../teardown/T35-recorded-agent-keys-and-added-key-rk.md), then start this setup again.

> [!EXPECTED]
>
> Two lines.
>
> `Identity added:`, the path of `sshepherd-test-rk` in your `.ssh` folder, and `(sshepherd test rk)`.
>
> `256`, the new key's fingerprint starting `SHA256:`, `sshepherd test rk` and `(ED25519)`.
>
> The fingerprint is different for every new key: note it, because the test looks for it.
