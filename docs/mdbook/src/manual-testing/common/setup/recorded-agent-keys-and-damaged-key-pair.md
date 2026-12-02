# Recorded Agent Keys And Damaged Key Pair Setup

> [!PURPOSE]
>
> Checks the console and the agent, records the keys the agent holds, and makes a damaged key pair: a `.pub` file that is not a public key, with a private key file beside it.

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
> Windows' `ssh-add`, which this setup and the test run, talks to the Windows agent only while `SSH_AUTH_SOCK` is not set.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 4. Record the keys the agent holds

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

### 5. Make the damaged key pair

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
> If it stopped because `sshepherd-test-add-damaged` is there, run the [Recorded Agent Keys And Damaged Key Pair Teardown](../teardown/recorded-agent-keys-and-damaged-key-pair.md), then start this setup again.

```text expected-result __unverified__
Name
----
sshepherd-test-add-damaged
sshepherd-test-add-damaged.pub
```
