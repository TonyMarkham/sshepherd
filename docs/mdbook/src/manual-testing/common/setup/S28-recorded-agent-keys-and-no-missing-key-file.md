# S28. Recorded Agent Keys And No Missing Key File Setup

> [!PURPOSE]
>
> Checks there is no file at the path the test names, and records the keys the agent holds.
>
> It changes nothing, so it has no teardown doc.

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

### 2. Check there is no file at the test's path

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

### 3. Record the keys the agent holds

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
