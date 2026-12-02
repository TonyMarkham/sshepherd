# S41. Recorded Agent Keys And Damaged Key File RD Setup

> [!PURPOSE]
>
> Records the keys the agent holds, and makes the damaged file `sshepherd-test-rd.pub`, holding text that is not a public key.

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

### 3. Make the damaged file

> [!WHY]
>
> The test names a `.pub` file that is not a public key.

> [!NOTE]
>
> This stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $file = "$HOME\.ssh\sshepherd-test-rd.pub"
    if (Test-Path $file) { throw "$file is left from an earlier test; run that test's teardown first" }
    Set-Content $file 'not a key'
    Get-Content $file
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-rd` is there, run the [T36. Recorded Agent Keys And Damaged Key File RD Teardown](../teardown/T36-recorded-agent-keys-and-damaged-key-file-rd.md), then start this setup again.

```text expected-result __unverified__
not a key
```
