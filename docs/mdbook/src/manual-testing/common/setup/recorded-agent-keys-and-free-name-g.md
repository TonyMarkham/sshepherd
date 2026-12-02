# Recorded Agent Keys And Free Name G Setup

> [!PURPOSE]
>
> Checks the console, records the keys the agent holds, and checks the test key's names are free, so a test can make `sshepherd-test-g` and show it was not added to the agent.

### 1. Check your .ssh folder exists

> [!WHY]
>
> `keys generate` makes its key files in your `.ssh` folder, and making a missing `.ssh` folder is not tested here.

```powershell shell-windows
Test-Path "$HOME\.ssh"
```

```text expected-result __unverified__
True
```

### 2. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> Windows' `ssh-add`, which this setup and its teardown run, talks to the Windows agent only while `SSH_AUTH_SOCK` is not set.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 3. Record the keys the agent holds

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

### 4. Check the test key's names are free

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
> If it stopped because `sshepherd-test-g` is there, run whichever of these teardowns belongs to the test that left it, then run this step again: [Recorded Agent Keys And Free Name G Teardown](../teardown/recorded-agent-keys-and-free-name-g.md) or [Recorded Default Agent And Key G Teardown](../teardown/recorded-default-agent-and-key-g.md).

> [!EXPECTED]
>
> One line: the path of `sshepherd-test-g` in your `.ssh` folder, then `is free`.
