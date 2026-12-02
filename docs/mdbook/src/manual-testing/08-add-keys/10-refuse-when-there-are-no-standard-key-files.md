# 10. Refuse When There Are No Standard Key Files

> [!PURPOSE]
>
> `sshepherd keys add`, with no key named and none of the standard key files `id_ed25519`, `id_ecdsa` and `id_rsa` in the `.ssh` folder, refuses with an error naming the folder and `keys generate`, without running `ssh-add`.

> [!SETUP]
>
> [S31. Recorded Agent Keys And Empty USERPROFILE](../common/setup/S31-recorded-agent-keys-and-empty-userprofile.md)

### 1. Add with no key named

> [!WHY]
>
> This checks the error when there are no standard key files.

```powershell shell-windows
sshepherd keys add
```

> [!NOTE]
>
> No passphrase is asked for, and there is no `ssh-add` output.
>
> The folder named is `sshepherd-test-home\.ssh`, not your own `.ssh` folder.

> [!EXPECTED]
>
> One line on standard error: `no standard key files in`, the path of `sshepherd-test-home\.ssh` in your temporary folder, then ``; `sshepherd keys generate` makes one``, and one code location in square brackets.

### 2. Confirm with Windows that the agent's keys are unchanged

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
> [T26. Recorded Agent Keys And Empty USERPROFILE](../common/teardown/T26-recorded-agent-keys-and-empty-userprofile.md)

> [!NEXT]
>
> [11. Add A Damaged Key File](11-add-a-damaged-key-file.md)
