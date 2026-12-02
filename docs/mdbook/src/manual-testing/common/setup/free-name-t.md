# Free Name T Setup

> [!PURPOSE]
>
> Checks the console, and checks the names of the test key `sshepherd-test-t` are free in your `.ssh` folder.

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
> A failure could make `sshepherd-test-t`, and the teardown deletes only what the test could have made.

> [!NOTE]
>
> This changes nothing, and stops with an error if a file of the test key `sshepherd-test-t` is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-t"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    "$key is free"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-t` is there, run whichever of these teardowns belongs to the test that left it, then run this step again: [Free Name T Teardown](../teardown/free-name-t.md) or [Recorded Agent Keys And Key T Teardown](../teardown/recorded-agent-keys-and-key-t.md).

> [!EXPECTED]
>
> One line: the path of `sshepherd-test-t` in your `.ssh` folder, then `is free`.
