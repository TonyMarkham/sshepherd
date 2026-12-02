# Recorded Agent Keys And Key S Setup

> [!PURPOSE]
>
> Checks the console and the agent, records the keys the agent holds, and makes the test key `sshepherd-test-s`.

### 1. Check your .ssh folder exists

> [!WHY]
>
> The tests add keys from your `.ssh` folder, and the setup makes its test key there.

```powershell shell-windows
Test-Path "$HOME\.ssh"
```

```text expected-result __unverified__
True
```

### 2. Check the agent is running and enabled

> [!WHY]
>
> The tests need a running, enabled agent to add keys to.

```powershell shell-windows
sshepherd status
```

> [!WARNING]
>
> If the first line does not start with `running (automatic)`, do not go on: if `sshepherd-test-agent.txt` is in your temporary folder, an earlier test's teardown is not finished, and the second line of that file names it: run that teardown; otherwise put the agent back with steps 3 to 6 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md), then run this step again.

> [!EXPECTED]
>
> Its first line starts with `running (automatic)`.

### 3. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> Windows' `ssh-add`, which this setup and its teardown run, talks to the Windows agent only while `SSH_AUTH_SOCK` is not set.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 4. Record the keys the agent holds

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

### 5. Make the test key

> [!WHY]
>
> The test adds this key while `SSH_AUTH_SOCK` points somewhere else.

> [!NOTE]
>
> This makes `sshepherd-test-s` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`.
>
> It stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-s"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test s'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-s` is there, run whichever of these teardowns belongs to the test that left it, then start this setup again: [Recorded Agent Keys And Key S Teardown](../teardown/recorded-agent-keys-and-key-s.md) or [Stopped Agent And Free Name S Teardown](../teardown/stopped-agent-and-free-name-s.md).

> [!EXPECTED]
>
> One line.
>
> `256`, the new key's fingerprint starting `SHA256:`, `sshepherd test s` and `(ED25519)`.
>
> The fingerprint is different for every new key: note it, because the test looks for it.
