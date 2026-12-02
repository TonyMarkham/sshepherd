# 04. Remove A Damaged Key File

> [!PURPOSE]
>
> `sshepherd keys remove`, given a `.pub` file that is not an OpenSSH public key, refuses with the error the [`keys remove` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-remove) gives for a key file that can't be read, and removes nothing.

> [!CAUTION]
>
> **Step 1 can't pass yet.**
>
> The [`keys remove` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-remove) refuses a key file that can't be read with `failed to read the public key file {path}: {reason}`, ending with one code location.
>
> Today sshepherd prints `skipped {path}: it is not an OpenSSH public key file` instead, ending with two code locations.
>
> Run step 1 anyway, because step 2 checks that it removed nothing; its output won't match the definition, so note step 1 as failed.

> [!SETUP]
>
> [S41. Recorded Agent Keys And Damaged Key File RD](../common/setup/S41-recorded-agent-keys-and-damaged-key-file-rd.md)

### 1. Remove by the damaged file

> [!WHY]
>
> This checks the error for a key file that can't be read.

> [!CAUTION]
>
> **This step can't pass yet.**
>
> The [`keys remove` definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-keys-remove) wants one line on standard error, `failed to read the public key file {path}: {reason}`, with the damaged file's path and the reason, then one code location in square brackets.
>
> Today sshepherd prints the line described below instead, followed by two code locations.
>
> Run it anyway, because step 2 needs it, and note this step as failed.

```powershell shell-windows
sshepherd keys remove "$HOME\.ssh\sshepherd-test-rd.pub"
```

> [!NOTE]
>
> This is what sshepherd prints today, not what the definition wants.
>
> The line ends with two code locations in square brackets, which this leaves out because their file, line and column change with the code.

> [!EXPECTED]
>
> One line on standard error: `skipped`, the path of `sshepherd-test-rd.pub` in your `.ssh` folder, then `: it is not an OpenSSH public key file`.

### 2. Confirm with Windows that nothing was removed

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
> [T36. Recorded Agent Keys And Damaged Key File RD](../common/teardown/T36-recorded-agent-keys-and-damaged-key-file-rd.md)

> [!NEXT]
>
> [05. Remove Needs A Key Or All](05-remove-needs-a-key-or-all.md)
