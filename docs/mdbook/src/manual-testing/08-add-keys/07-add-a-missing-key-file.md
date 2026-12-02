# 07. Add A Missing Key File

> [!PURPOSE]
>
> `sshepherd keys add`, given a path where there is no private key file, refuses with an error naming the path and `keys list`, without running `ssh-add`.

> [!SETUP]
>
> [S28. Recorded Agent Keys And No Missing Key File](../common/setup/S28-recorded-agent-keys-and-no-missing-key-file.md)

### 1. Add a key file that does not exist

> [!WHY]
>
> This checks the error for a path with no private key file.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-missing"
```

> [!NOTE]
>
> No passphrase is asked for, and there is no `ssh-add` output.

> [!EXPECTED]
>
> One line: `there is no private key file at`, the path of `sshepherd-test-missing` in your `.ssh` folder, then ``; `sshepherd keys list` shows your key files``, and one code location in square brackets.

### 2. Check the error is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the error should not show.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-missing" 2>$null
```

```text expected-result __unverified__
```

### 3. Confirm with Windows that the agent's keys are unchanged

> [!WHY]
>
> This checks the refusal left the agent alone.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines step 3 of the setup recorded.

> [!TEARDOWN]
>
> No teardown is needed.

> [!NEXT]
>
> [08. Add An Unknown Fingerprint](08-add-an-unknown-fingerprint.md)
