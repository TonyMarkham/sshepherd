# Recorded Agent Keys And No Missing Key File Setup

> [!PURPOSE]
>
> Checks the console and the agent, checks there is no file at the path the test names, and records the keys the agent holds.
>
> It changes nothing, so it has no teardown doc.

### 1. Check your .ssh folder exists

> [!WHY]
>
> The test names a path in your `.ssh` folder.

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
> Windows' `ssh-add`, which this setup runs, talks to the Windows agent only while `SSH_AUTH_SOCK` is not set.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 4. Check there is no file at the test's path

> [!WHY]
>
> The test needs a path where there is no private key file.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-missing"
```

> [!WARNING]
>
> If it prints `True`, there is a file named `sshepherd-test-missing` in your `.ssh` folder.
>
> No test makes one, so it is not left from a test: do not move or delete it, and skip this test instead: go on to [08. Add An Unknown Fingerprint](../../08-add-keys/08-add-an-unknown-fingerprint.md).

```text expected-result __unverified__
False
```

### 5. Record the keys the agent holds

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
