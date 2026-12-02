# 08. Add An Unknown Fingerprint

> [!PURPOSE]
>
> `sshepherd keys add`, given a fingerprint that no key file in your `.ssh` folder has, refuses with an error naming the folder and the fingerprint and saying to give the key file's path instead.

> [!SETUP]
>
> [S29. Recorded Agent Keys](../common/setup/S29-recorded-agent-keys.md)

### 1. Add a fingerprint no key file has

> [!WHY]
>
> This checks the error for a fingerprint with no key file.

> [!NOTE]
>
> The fingerprint is `SHA256:` followed by 43 `A`s, the fingerprint of no real key.

```powershell shell-windows
sshepherd keys add SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA
```

> [!NOTE]
>
> No passphrase is asked for, and there is no `ssh-add` output.

> [!EXPECTED]
>
> One line: `no key file in`, the path of your `.ssh` folder, ` has the fingerprint SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA; give the key file's path instead`, and one code location in square brackets.

### 2. Check the error is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the error should not show.

```powershell shell-windows
sshepherd keys add SHA256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA 2>$null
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
> The same lines step 2 of the setup recorded.

> [!TEARDOWN]
>
> No teardown is needed.

> [!NEXT]
>
> [09. Add The Standard Key Files](09-add-the-standard-key-files.md)
