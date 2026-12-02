# Key K And A Damaged Key File Setup

> [!PURPOSE]
>
> Checks the console and the agent, then makes a good test key and a `.pub` file that is not a public key, both in your `.ssh` folder.

### 1. Check your .ssh folder exists

> [!WHY]
>
> The test lists the key files in your `.ssh` folder, and this setup makes its test key there.

```powershell shell-windows
Test-Path "$HOME\.ssh"
```

```text expected-result __unverified__
True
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

### 3. Check the agent is running

> [!WHY]
>
> `keys list` asks a running agent for its keys, and the teardown takes the test keys out of it.

```powershell shell-windows
& {
    $service = Get-Service ssh-agent
    if ($service.Status -ne 'Running' -or "$($service.StartType)" -ne 'Automatic') { throw "the agent is $($service.Status) $($service.StartType); this test needs it Running Automatic" }
    "$($service.Status) $($service.StartType)"
}
```

> [!WARNING]
>
> If it stopped, do not go on: if `sshepherd-test-agent.txt` is in your temporary folder, an earlier test's teardown is not finished, and the second line of that file names it: run that teardown; otherwise put the agent back with steps 3 to 6 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md), then run this step again.

```text expected-result __unverified__
Running Automatic
```

### 4. Make a good test key and a damaged key file

> [!WHY]
>
> The test needs a `.pub` file that is not a key beside one that is.

> [!NOTE]
>
> This makes `sshepherd-test-k`, with no passphrase, using Windows' own `ssh-keygen`, and `sshepherd-test-bad.pub`, which holds the words `not a key`.
>
> It stops with an error, and makes nothing, if a file of any of those names is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-k"
    $bad = "$HOME\.ssh\sshepherd-test-bad.pub"
    foreach ($file in $key, "$key.pub", $bad, "$HOME\.ssh\sshepherd-test-bad") {
        if (Test-Path $file) { throw "$file is left from an earlier test; run that test's teardown first" }
    }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test k'
    Set-Content $bad 'not a key'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-k` or `sshepherd-test-bad` is there, run the [Key K And A Damaged Key File Teardown](../teardown/key-k-and-a-damaged-key-file.md), then run this step again.

> [!EXPECTED]
>
> One line: `256`, the new key's fingerprint starting `SHA256:`, `sshepherd test k` and `(ED25519)`.
>
> The fingerprint is different for every new key: note it, because the test looks for it.
