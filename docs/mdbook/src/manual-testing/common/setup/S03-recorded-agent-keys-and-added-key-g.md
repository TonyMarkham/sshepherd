# S03. Recorded Agent Keys And Added Key G Setup

> [!PURPOSE]
>
> Records the keys the agent holds, and makes the test key `sshepherd-test-g` and adds it to the agent.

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

### 2. Check that no test key is left from an earlier run

> [!WHY]
>
> Step 4 makes `sshepherd-test-g`, and must never write over a key of that name.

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
> If it stopped because `sshepherd-test-g` is there, run whichever of these teardowns belongs to the test that left it, then start this setup again: [T09. Recorded Agent Keys And Free Name G Teardown](../teardown/T09-recorded-agent-keys-and-free-name-g.md) or [T02. Recorded Agent Keys And Added Key G Teardown](../teardown/T02-recorded-agent-keys-and-added-key-g.md).

```text expected-result __unverified__
no sshepherd-test-g key files are there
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
> Keep the output: the teardown checks the agent against it.

### 4. Make the test key and add it to the agent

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
> If it stopped, run the [T02. Recorded Agent Keys And Added Key G Teardown](../teardown/T02-recorded-agent-keys-and-added-key-g.md), which deletes `sshepherd-test-g`, then start this setup again.

> [!EXPECTED]
>
> Two lines.
>
> The first is `Identity added:`, the path of `sshepherd-test-g` in your `.ssh` folder, and `(sshepherd test g)`.
>
> The second is `256`, the new key's fingerprint starting `SHA256:`, `sshepherd test g` and `(ED25519)`.
>
> The fingerprint is different for every new key: note it, because step 4 of the test looks for it.
