# Recorded Agent Keys And Damaged Key File RD Setup

> [!PURPOSE]
>
> Checks the console and the agent, records the keys the agent holds, and makes the damaged file `sshepherd-test-rd.pub`, holding text that is not a public key.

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
> The test names a file in your `.ssh` folder, and the setup makes it there.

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

### 5. Make the damaged file

> [!WHY]
>
> The test names a `.pub` file that is not a public key.

> [!NOTE]
>
> This stops with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $file = "$HOME\.ssh\sshepherd-test-rd.pub"
    if (Test-Path $file) { throw "$file is left from an earlier test; run that test's teardown first" }
    Set-Content $file 'not a key'
    Get-Content $file
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-rd` is there, run the [Recorded Agent Keys And Damaged Key File RD Teardown](../teardown/recorded-agent-keys-and-damaged-key-file-rd.md), then start this setup again.

```text expected-result __unverified__
not a key
```
