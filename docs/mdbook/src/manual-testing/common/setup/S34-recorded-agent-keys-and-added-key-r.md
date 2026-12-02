# S34. Recorded Agent Keys And Added Key R Setup

> [!PURPOSE]
>
> Records the keys the agent holds, and makes the test key `sshepherd-test-r` and adds it to the agent.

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
> The test checks this key is still in the agent after a restart.

> [!NOTE]
>
> This makes `sshepherd-test-r` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`, then adds it to the agent with Windows' own `ssh-add`.
>
> It stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-r"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test r'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-r` is there, run whichever of these teardowns belongs to the test that left it, then start this setup again: [T14. Free Name R Teardown](../teardown/T14-free-name-r.md) or [T29. Recorded Agent Keys And Added Key R Teardown](../teardown/T29-recorded-agent-keys-and-added-key-r.md).

> [!EXPECTED]
>
> One line.
>
> `Identity added:`, the path of `sshepherd-test-r` in your `.ssh` folder, and `(sshepherd test r)`.
