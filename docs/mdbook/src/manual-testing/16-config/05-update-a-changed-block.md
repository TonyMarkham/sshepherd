# 05. Update A Changed Block

> [!PURPOSE]
>
> `sshepherd config`, on a `~/.ssh/config` whose block was changed by hand, puts the block right where it is, and leaves every line outside it as it is.

> [!SETUP]
>
> [S63. Test SSH Config With A Changed Block](../common/setup/S63-test-ssh-config-with-a-changed-block.md)

### 1. Run config

> [!WHY]
>
> The block's `IdentityAgent` line names a pipe nobody serves, so `config` must put it right.

```powershell shell-windows
sshepherd config
```

> [!EXPECTED]
>
> Five lines.
>
> The first is the full path of your `~/.ssh/config`, such as `C:\Users\` followed by your user name and `\.ssh\config`, then ` gets this block:`.
>
> The next three are indented by two spaces: `# sshepherd: start of managed block`, `IdentityAgent //./pipe/openssh-ssh-agent` and `# sshepherd: end of managed block`.
>
> The last is `updated the sshepherd block in ` followed by the same path as the first line.

### 2. Check only the block changed

> [!WHY]
>
> The line before the block, and the lines after it, are the test's own, so they must be unchanged, and the block must stay between them.

```powershell shell-windows
Get-Content "$HOME\.ssh\config"
```

```text expected-result __unverified__
# sshepherd-test: a line before the block
# sshepherd: start of managed block
IdentityAgent //./pipe/openssh-ssh-agent
# sshepherd: end of managed block

Host sshepherd-test.invalid
    User sshepherd-test
```

### 3. Check where ssh now looks

> [!WHY]
>
> This checks `ssh` reads the corrected line.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent'
```

```text expected-result __unverified__
identityagent //./pipe/openssh-ssh-agent
```

> [!TEARDOWN]
>
> [T56. Test SSH Config](../common/teardown/T56-test-ssh-config.md)

> [!NEXT]
>
> [06. Keep The File's Access List](06-keep-the-file-access-list.md)
