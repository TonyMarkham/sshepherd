# Keys L, M And O Setup

> [!PURPOSE]
>
> Checks the console and the agent, records the keys the agent holds, then makes three test keys and adds two of them to the agent, so `keys list` has a key file the agent does not hold, one it holds, and a key it holds with no file in `.ssh`.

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

### 4. Record the keys the agent holds

> [!WHY]
>
> The teardown checks the agent against this list once the test keys are out.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or `The agent has no identities.`
>
> Keep the output: the teardown checks the agent against it.

### 5. Make the three test keys

> [!WHY]
>
> The test needs a key file the agent does not hold, one it holds, and a key the agent holds with no file in `.ssh`.

> [!NOTE]
>
> This makes three test keys with no passphrase, using Windows' own `ssh-keygen`: `sshepherd-test-l` in `.ssh`, which is not added to the agent; `sshepherd-test-m` in `.ssh`, which is added; and `sshepherd-test-o` in your temporary folder, which is added.
>
> It stops with an error, and makes nothing, if a file of any of those names is already there.

```powershell shell-windows
& {
    $keygen = "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe"
    $sshAdd = "$env:SystemRoot\System32\OpenSSH\ssh-add.exe"
    $keys = "$HOME\.ssh\sshepherd-test-l", "$HOME\.ssh\sshepherd-test-m", "$env:TEMP\sshepherd-test-o"
    foreach ($key in $keys) {
        if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    }
    foreach ($key in $keys) {
        $name = (Split-Path $key -Leaf) -replace '^sshepherd-test-', 'sshepherd test '
        & $keygen -q -t ed25519 -f $key -N '' -C $name
    }
    & $sshAdd "$HOME\.ssh\sshepherd-test-m" "$env:TEMP\sshepherd-test-o"
    foreach ($key in $keys) { & $keygen -lf "$key.pub" }
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-l` or `sshepherd-test-m` or `sshepherd-test-o` is there, run the [Keys L, M And O Teardown](../teardown/keys-l-m-and-o.md), then run this step again.

> [!EXPECTED]
>
> Five lines.
>
> The first two are `Identity added:`, the path of the key and its comment in brackets: `sshepherd-test-m` in your `.ssh` folder with `(sshepherd test m)`, then `sshepherd-test-o` in your temporary folder with `(sshepherd test o)`.
>
> The last three are `256`, a fingerprint starting `SHA256:`, the comment and `(ED25519)`, for `sshepherd test l`, `sshepherd test m` and `sshepherd test o` in that order.
>
> The fingerprints are different for every new key: note them, because the test looks for them.
