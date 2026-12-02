# S32. Recorded Agent Keys And Damaged Key Pair Setup

> [!PURPOSE]
>
> Records the keys the agent holds, and makes a damaged key pair: a `.pub` file that is not a public key, with a private key file beside it.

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
> The test checks the agent's keys are unchanged against this list.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or `The agent has no identities.`
>
> Keep the output: it is checked against later.

### 3. Make the damaged key pair

> [!WHY]
>
> The private key file beside the `.pub` lets sshepherd get as far as reading the `.pub`.

> [!NOTE]
>
> This makes `sshepherd-test-add-damaged`, holding `x`, and `sshepherd-test-add-damaged.pub`, holding `not a key`, in your `.ssh` folder.
>
> It stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-add-damaged"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    Set-Content "$key.pub" 'not a key'
    Set-Content $key 'x'
    Get-ChildItem "$key*" | Select-Object Name
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-add-damaged` is there, run the [T27. Recorded Agent Keys And Damaged Key Pair Teardown](../teardown/T27-recorded-agent-keys-and-damaged-key-pair.md), then start this setup again.

```text expected-result __unverified__
Name
----
sshepherd-test-add-damaged
sshepherd-test-add-damaged.pub
```
