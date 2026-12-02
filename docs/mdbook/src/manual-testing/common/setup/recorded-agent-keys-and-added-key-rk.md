# Recorded Agent Keys And Added Key RK Setup

> [!PURPOSE]
>
> Checks the console and the agent, records the keys the agent holds, and makes the test key `sshepherd-test-rk` and adds it to the agent.

### 1. Check that 01. Add By Private Key File has passed

> [!WHY]
>
> That test shows the test keys' `keys list` rows are right, which this test relies on.

> [!WARNING]
>
> If it did not pass, skip this test and note in your report why: nothing has been changed yet, so there is nothing to tear down.

> [!EXPECTED]
>
> Your report records [01. Add By Private Key File](../../08-add-keys/01-add-by-private-key-file.md) as passed.

### 2. Check your .ssh folder exists

> [!WHY]
>
> The test works with keys whose files are in your `.ssh` folder, and the setup makes its test key there.

```powershell shell-windows
Test-Path "$HOME\.ssh"
```

```text expected-result __unverified__
True
```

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

### 5. Make the test key and add it to the agent

> [!WHY]
>
> The test removes this key by its private key file, then by its `.pub` file.

> [!NOTE]
>
> This makes `sshepherd-test-rk` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`, then adds it to the agent with Windows' own `ssh-add`.
>
> It stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rk"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test rk'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-rk` is there, run the [Recorded Agent Keys And Added Key RK Teardown](../teardown/recorded-agent-keys-and-added-key-rk.md), then start this setup again.

> [!EXPECTED]
>
> Two lines.
>
> `Identity added:`, the path of `sshepherd-test-rk` in your `.ssh` folder, and `(sshepherd test rk)`.
>
> `256`, the new key's fingerprint starting `SHA256:`, `sshepherd test rk` and `(ED25519)`.
>
> The fingerprint is different for every new key: note it, because the test looks for it.
