# S23. Recorded Agent Keys And Added Key H Setup

> [!PURPOSE]
>
> Records the keys the agent holds, and makes the test key `sshepherd-test-h` and adds it to the agent.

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
> The test adds a key the agent already holds.

> [!NOTE]
>
> This makes `sshepherd-test-h` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`, then adds it to the agent with Windows' own `ssh-add`.
>
> It stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-h"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test h'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-h` is there, run the [T20. Recorded Agent Keys And Added Key H Teardown](../teardown/T20-recorded-agent-keys-and-added-key-h.md), then start this setup again.

```text expected-result
Identity added: C:\Users\tony\.ssh\sshepherd-test-h (sshepherd test h)
256 SHA256:8bqVmN8FV9xfBz5bviqVQA2sTkkdt4HtjDL/XtIdnSA sshepherd test h (ED25519)
```
