# Recorded Default Agent And Key G Setup

> [!PURPOSE]
>
> Makes `ssh` use the Windows `ssh-agent` service and no other agent, after recording `SSH_AUTH_SOCK`, then records the keys the agent holds and its state and startup type, and makes the test key `sshepherd-test-g` and adds it to the agent.

### 1. Check that no other SSH agent is running

> [!WHY]
>
> Another running agent changes what `sshepherd status` prints, and the test expects only the Windows service.

```powershell shell-windows
Get-Process ssh-agent, pageant -ErrorAction SilentlyContinue | Select-Object Name, Id
```

> [!WARNING]
>
> If it lists `pageant`, or more than one `ssh-agent`, stop here: close that program, then start this setup again.

> [!EXPECTED]
>
> A table with a `Name` and an `Id` column, and one row: `ssh-agent`, with its process ID.
>
> The process ID varies between runs.

### 2. Check that ssh has no IdentityAgent setting

> [!WHY]
>
> An `IdentityAgent` setting points `ssh` at another agent, and the test expects `ssh` to use the Windows service.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent '
```

> [!WARNING]
>
> If it prints an `identityagent` line, stop here: the test needs no `IdentityAgent` line in `~/.ssh/config`.

```text expected-result __unverified__
```

### 3. Record SSH_AUTH_SOCK

> [!WHY]
>
> The teardown compares `SSH_AUTH_SOCK` with this value after step 4 removes it.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

If `SSH_AUTH_SOCK` is not set:

```text expected-result __unverified__
```

If `SSH_AUTH_SOCK` is set:

> [!EXPECTED]
>
> Its path, which varies between machines.
>
> Keep it: the teardown compares against it.

### 4. Take SSH_AUTH_SOCK out of this console

> [!WHY]
>
> With `SSH_AUTH_SOCK` unset, `ssh` uses the Windows service's pipe, as the test expects.

> [!NOTE]
>
> Run the rest of the test in this console: a new console gets `SSH_AUTH_SOCK` back if it is set for your account.

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK -ErrorAction SilentlyContinue
```

```text expected-result __unverified__
```

### 5. Check that no test key is left from an earlier run

> [!WHY]
>
> Step 8 makes `sshepherd-test-g`, and must never write over a key of that name.

> [!NOTE]
>
> This changes nothing.
>
> It stops with an error if a key file named `sshepherd-test-g` is in your `.ssh` folder, left by an earlier run of [01. Disable A Running Agent](../../04-enable-and-disable/01-disable-a-running-agent.md) or of [01. Generate A Key In The .ssh Folder](../../07-generate-keys/01-generate-a-key-in-the-ssh-folder.md), which makes a key of the same name.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-g"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier run of Disable A Running Agent or Generate A Key In The .ssh Folder; run that test's teardown first" }
    'no sshepherd-test-g key files are there'
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-g` is there, run whichever of these teardowns belongs to the test that left it, then start this setup again: [Recorded Agent Keys And Free Name G Teardown](../teardown/recorded-agent-keys-and-free-name-g.md) or [Recorded Default Agent And Key G Teardown](../teardown/recorded-default-agent-and-key-g.md).

```text expected-result __unverified__
no sshepherd-test-g key files are there
```

### 6. Record the keys the agent holds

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
> Keep the output: the teardown checks the agent against it.

### 7. Record the agent's state and startup type

> [!WHY]
>
> The teardown puts back the state and startup type recorded here.

> [!NOTE]
>
> This stops with an error, and records nothing, if a record from an earlier test is still there.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run the $(@(Get-Content $record)[1]) first" }
    $service = Get-Service ssh-agent
    "$($service.Status) $($service.StartType)", 'Recorded Default Agent And Key G Teardown' | Set-Content $record
    Get-Content $record -TotalCount 1
}
```

> [!WARNING]
>
> If it stopped because a record is there, do not go on: run the teardown its message names, then start this setup again.

```text expected-result __unverified__
Running Automatic
```

### 8. Make the test key and add it to the agent

> [!WHY]
>
> The test shows that disabling the agent keeps the keys it holds, so it needs a key of its own in the agent.

> [!NOTE]
>
> This makes `sshepherd-test-g`, with no passphrase, using Windows' own `ssh-keygen`, and adds it with Windows' own `ssh-add`.
>
> It checks for the key files again, and makes nothing if they are there, so it never writes over a key.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-g"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier run of Disable A Running Agent or Generate A Key In The .ssh Folder; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test g'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!WARNING]
>
> If it stopped, the record from step 7 is already written: run the [Recorded Default Agent And Key G Teardown](../teardown/recorded-default-agent-and-key-g.md), which deletes the record and `sshepherd-test-g`, then start this setup again.

> [!EXPECTED]
>
> Two lines.
>
> The first is `Identity added:`, the path of `sshepherd-test-g` in your `.ssh` folder, and `(sshepherd test g)`.
>
> The second is `256`, the new key's fingerprint starting `SHA256:`, `sshepherd test g` and `(ED25519)`.
>
> The fingerprint is different for every new key: note it, because step 4 of the test looks for it.
