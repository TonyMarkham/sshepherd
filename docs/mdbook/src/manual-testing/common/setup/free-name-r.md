# Free Name R Setup

> [!PURPOSE]
>
> Checks the console, and checks the names of the test key `sshepherd-test-r` are free both in your temporary folder, where the test puts it, and in `.ssh`, where it must not go.

### 1. Check your .ssh folder exists

> [!WHY]
>
> `keys generate` makes its key files in your `.ssh` folder, and making a missing `.ssh` folder is not tested here.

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

### 3. Check the test key's names are free

> [!WHY]
>
> The test makes `sshepherd-test-r` in your temporary folder and checks it is not in `.ssh`, so neither may already be there.

> [!NOTE]
>
> This changes nothing, and stops with an error if any of those files is already there.

```powershell shell-windows
& {
    foreach ($key in "$env:TEMP\sshepherd-test-r", "$HOME\.ssh\sshepherd-test-r") {
        if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    }
    "$env:TEMP\sshepherd-test-r is free"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-r` is there, run whichever of these teardowns belongs to the test that left it, then run this step again: [Free Name R Teardown](../teardown/free-name-r.md) or [Recorded Agent And Added Key R Teardown](../teardown/recorded-agent-and-added-key-r.md).

> [!EXPECTED]
>
> One line: the path of `sshepherd-test-r` in your temporary folder, then `is free`.
