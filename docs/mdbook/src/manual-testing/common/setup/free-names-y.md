# Free Names Y Setup

> [!PURPOSE]
>
> Checks the console, and checks that no file a `sshepherd-test-y` key could make is in your `.ssh` folder yet.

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
> A failure could make a key under either name, and the teardown deletes only what the test could have made.

> [!NOTE]
>
> This checks that neither the private key and `.pub` the name points at, nor a key wrongly named after the `.pub`, is there.
>
> It changes nothing, and stops with an error if one is already there.

```powershell shell-windows
& {
    foreach ($file in "sshepherd-test-y", "sshepherd-test-y.pub", "sshepherd-test-y.pub.pub") {
        if (Test-Path "$HOME\.ssh\$file") { throw "$HOME\.ssh\$file is left from an earlier test; run that test's teardown first" }
    }
    "the sshepherd-test-y names are free"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-y` is there, run the [Free Names Y Teardown](../teardown/free-names-y.md), then run this step again.

```text expected-result __unverified__
the sshepherd-test-y names are free
```
