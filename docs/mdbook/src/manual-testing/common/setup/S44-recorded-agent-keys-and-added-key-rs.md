# S44. Recorded Agent Keys And Added Key RS Setup

> [!PURPOSE]
>
> Records the keys the agent holds, and makes the test key `sshepherd-test-rs` and adds it to the agent.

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

```text expected-result
```

### 2. Record the keys the agent holds

> [!WHY]
>
> The test, and the teardown, check the agent against this list.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result
The agent has no identities.
```

### 3. Make the test key and add it to the agent

> [!WHY]
>
> The test removes this key, then restarts the agent to check it stays out.

> [!NOTE]
>
> This makes `sshepherd-test-rs` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`, then adds it to the agent with Windows' own `ssh-add`.
>
> It stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rs"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test rs'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-rs` is there, run the [T39. Recorded Agent Keys And Added Key RS Teardown](../teardown/T39-recorded-agent-keys-and-added-key-rs.md), then start this setup again.

```text expected-result
Identity added: C:\Users\tony\.ssh\sshepherd-test-rs (sshepherd test rs)
256 SHA256:Wn3vK8qTz5cR1bXm7LyHs4dJf0pGu9eAo2iNk6tQw+A sshepherd test rs (ED25519)
```
