# Disabled Stopped Agent And Key LD Setup

> [!PURPOSE]
>
> Checks the console, records the agent's state and startup type, makes a test key, then disables the agent and stops it, so a test starts from a stopped, disabled agent with a known key file.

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

### 3. Record the agent's state and startup type

> [!WHY]
>
> The teardown puts back the state and startup type recorded here.

> [!NOTE]
>
> This stops with an error, and records nothing, if a record from an earlier test is still there, or if the agent is not running with startup type Automatic, as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) needs.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run the $(@(Get-Content $record)[1]) first" }
    $service = Get-Service ssh-agent
    if ("$($service.Status) $($service.StartType)" -ne 'Running Automatic') { throw "the agent is $($service.Status) $($service.StartType), not Running Automatic as Before You Start needs; put it back with steps 3 to 6 of Before You Start" }
    "$($service.Status) $($service.StartType)", 'Disabled Stopped Agent And Key LD Teardown' | Set-Content $record
    Get-Content $record -TotalCount 1
}
```

> [!WARNING]
>
> If it stopped because a record is there, do not go on: run the teardown its message names, then run this step again.
>
> If it stopped because the agent is not Running Automatic, put it back with steps 3 to 6 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md), then run this step again.

```text expected-result __unverified__
Running Automatic
```

### 4. Make the test key

> [!WHY]
>
> `keys list` needs a known key file to list.

> [!NOTE]
>
> This makes `sshepherd-test-ld` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`.
>
> It stops with an error, and makes nothing, if a file of the test key is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-ld"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test ld'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!WARNING]
>
> If it stopped, the record from the step before is already written: run the [Disabled Stopped Agent And Key LD Teardown](../teardown/disabled-stopped-agent-and-key-ld.md), which deletes the record and `sshepherd-test-ld`, then start this setup again.

> [!EXPECTED]
>
> One line: `256`, the new key's fingerprint starting `SHA256:`, `sshepherd test ld` and `(ED25519)`.
>
> The fingerprint is different for every new key: note it, because the test looks for it.

### 5. Disable the agent

> [!WHY]
>
> The test needs a disabled agent.

> [!CAUTION]
>
> This step and the next disable the agent and then stop it, so `ssh` and `git` can't use your keys until the teardown starts the agent again.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: do not run the rest of the setup, and go straight to the teardown.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt, so approve it.
>
> ```powershell shell-windows
> sshepherd disable --elevate
> ```
>
> ```text expected-result __unverified__
> disabled the SSH agent; it keeps running until `sshepherd stop` stops it
> ```

### 6. Stop the agent

> [!WHY]
>
> The test starts from a stopped, disabled agent.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: do not run the rest of the setup, and go straight to the teardown.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt, so approve it.
>
> ```powershell shell-windows
> sshepherd stop --elevate
> ```
>
> ```text expected-result __unverified__
> stopped the SSH agent; its keys are kept, and come back when it starts
> ```
