# S37. Recorded Agent Keys And Free Name D Setup

> [!PURPOSE]
>
> Records the keys the agent holds, and checks the test key `sshepherd-test-d` does not exist yet.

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

### 3. Check the test key does not exist

> [!WHY]
>
> The test makes `sshepherd-test-d`, and must never write over a key of that name.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-d", "$HOME\.ssh\sshepherd-test-d.pub"
```

> [!WARNING]
>
> If either line prints `True`, a file is left from an earlier run: run whichever of these teardowns belongs to the test that left it, then start this setup again: [T46. Disabled Stopped Agent And Free Name D Teardown](../teardown/T46-disabled-stopped-agent-and-free-name-d.md), [T32. Recorded Agent Keys And Free Name D Teardown](../teardown/T32-recorded-agent-keys-and-free-name-d.md) or [T45. Stopped Agent And Free Name D Teardown](../teardown/T45-stopped-agent-and-free-name-d.md).

```text expected-result __unverified__
False
False
```
