# Recorded Agent Keys And Added Key LU Setup

> [!PURPOSE]
>
> Checks the console and the agent, records the keys the agent holds, and makes the test key `sshepherd-test-lu` and adds it to the agent.

### 1. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> Windows' `ssh-add`, which this setup and its teardown run, talks to the Windows agent only while `SSH_AUTH_SOCK` is not set.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 2. Check that ssh has no IdentityAgent setting

> [!WHY]
>
> An `IdentityAgent` setting points `ssh` at another agent, and the `sshepherd status` check in the test expects `ssh` to use the Windows agent.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent '
```

> [!WARNING]
>
> If it prints an `identityagent` line, stop here: the test needs no `IdentityAgent` line in `~/.ssh/config`.

```text expected-result __unverified__
```

### 3. Check the agent is running and enabled

> [!WHY]
>
> `keys lock` needs a running, enabled agent; a stopped or disabled one is checked in feature 12.

```powershell shell-windows
sshepherd status
```

> [!WARNING]
>
> If the first line does not start with `running (automatic)`, do not go on: if `sshepherd-test-agent.txt` is in your temporary folder, an earlier test's teardown is not finished, and the second line of that file names it: run that teardown; otherwise put the agent back with steps 3 to 6 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md), then run this step again.

> [!EXPECTED]
>
> Its first line starts with `running (automatic)`.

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

### 5. Make the test key and add it to the agent

> [!WHY]
>
> The agent then holds at least one key, so a lock that did take hold would show.

> [!NOTE]
>
> This makes `sshepherd-test-lu` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`, then adds it to the agent with Windows' own `ssh-add`.
>
> It stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-lu"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test lu'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-lu` is there, run the [Recorded Agent Keys And Added Key LU Teardown](../teardown/recorded-agent-keys-and-added-key-lu.md), then start this setup again.

> [!EXPECTED]
>
> One line.
>
> `Identity added:`, the path of `sshepherd-test-lu` in your `.ssh` folder, and `(sshepherd test lu)`.
