# Recorded Agent Keys And Free Name D Setup

> [!PURPOSE]
>
> Checks the console and the agent, records the keys the agent holds, and checks the test key `sshepherd-test-d` does not exist yet.

### 1. Check that the tests keys add-new builds on have passed

> [!WHY]
>
> `keys add-new` prints the messages of `keys generate` and `keys add`, which these two tests check.

> [!WARNING]
>
> If either did not pass, skip this test and note in your report why: nothing has been changed yet, so there is nothing to tear down.

> [!EXPECTED]
>
> Your report records [01. Generate A Key In The .ssh Folder](../../07-generate-keys/01-generate-a-key-in-the-ssh-folder.md) and [01. Add By Private Key File](../../08-add-keys/01-add-by-private-key-file.md) as passed.

### 2. Check your .ssh folder exists

> [!WHY]
>
> `keys add-new` makes its key files in your `.ssh` folder.

```powershell shell-windows
Test-Path "$HOME\.ssh"
```

```text expected-result __unverified__
True
```

### 3. Check the agent is running and enabled

> [!WHY]
>
> `keys add-new` needs a running, enabled agent to add its key to.

```powershell shell-windows
sshepherd status
```

> [!WARNING]
>
> If the first line does not start with `running (automatic)`, do not go on: if `sshepherd-test-agent.txt` is in your temporary folder, an earlier test's teardown is not finished, and the second line of that file names it: run that teardown; otherwise put the agent back with steps 3 to 6 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md), then run this step again.

> [!EXPECTED]
>
> Its first line starts with `running (automatic)`.

### 4. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> Windows' `ssh-add`, which this setup and its teardown run, talks to the Windows agent only while `SSH_AUTH_SOCK` is not set.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 5. Record the keys the agent holds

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

### 6. Check the test key does not exist

> [!WHY]
>
> The test makes `sshepherd-test-d`, and must never write over a key of that name.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-d", "$HOME\.ssh\sshepherd-test-d.pub"
```

> [!WARNING]
>
> If either line prints `True`, a file is left from an earlier run: run whichever of these teardowns belongs to the test that left it, then start this setup again: [Disabled Stopped Agent And Free Name D Teardown](../teardown/disabled-stopped-agent-and-free-name-d.md), [Recorded Agent Keys And Free Name D Teardown](../teardown/recorded-agent-keys-and-free-name-d.md) or [Stopped Agent And Free Name D Teardown](../teardown/stopped-agent-and-free-name-d.md).

```text expected-result __unverified__
False
False
```
