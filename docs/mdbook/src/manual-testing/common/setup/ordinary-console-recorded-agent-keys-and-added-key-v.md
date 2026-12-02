# Ordinary Console, Recorded Agent Keys And Added Key V Setup

> [!PURPOSE]
>
> Checks the console is not elevated and `SSH_AUTH_SOCK` is not set, records the keys the agent holds, and makes the test key `sshepherd-test-v` and adds it to the agent.

### 1. Check this console is not elevated

> [!WHY]
>
> In an elevated console `--elevate` runs the command without starting an elevated copy, and the test would mean nothing.

```powershell shell-windows
([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
```

> [!WARNING]
>
> If it prints `True`, close this console, open an ordinary one, change to the root of the repository, set the `sshepherd` alias as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) says, and check again.
>
> Do not go on until it prints `False`.

```text expected-result __unverified__
False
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
> The teardown checks the agent against this list once the test key is out.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or `The agent has no identities.`
>
> Keep the output: it is checked against later.

### 4. Make the test key and add it to the agent

> [!WHY]
>
> The test looks for this key in both listings, `in agent`.

> [!NOTE]
>
> This makes `sshepherd-test-v` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`, then adds it to the agent with Windows' own `ssh-add`.
>
> It stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-v"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test v'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-v` is there, run the [Ordinary Console, Recorded Agent Keys And Added Key V Teardown](../teardown/ordinary-console-recorded-agent-keys-and-added-key-v.md), then start this setup again.

> [!EXPECTED]
>
> Two lines.
>
> `Identity added:`, the path of `sshepherd-test-v` in your `.ssh` folder, and `(sshepherd test v)`.
>
> `256`, the new key's fingerprint starting `SHA256:`, `sshepherd test v` and `(ED25519)`.
>
> The fingerprint is different for every new key: note it, because the test looks for it.
