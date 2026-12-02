# S12. Recorded Agent Keys And Free Name G Setup

> [!PURPOSE]
>
> Records the keys the agent holds, and checks the test key's names are free, so a test can make `sshepherd-test-g` and show it was not added to the agent.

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

### 3. Check the test key's names are free

> [!WHY]
>
> The test makes `sshepherd-test-g`, and must never write over a key of that name.

> [!NOTE]
>
> This changes nothing, and stops with an error if a file of the test key `sshepherd-test-g` is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-g"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    "$key is free"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-g` is there, run whichever of these teardowns belongs to the test that left it, then run this step again: [T09. Recorded Agent Keys And Free Name G Teardown](../teardown/T09-recorded-agent-keys-and-free-name-g.md) or [T02. Recorded Agent Keys And Added Key G Teardown](../teardown/T02-recorded-agent-keys-and-added-key-g.md).

> [!EXPECTED]
>
> One line: the path of `sshepherd-test-g` in your `.ssh` folder, then `is free`.
