# 04. Block Already Up To Date

> [!PURPOSE]
>
> `sshepherd config`, on a `~/.ssh/config` that already holds its block as it should be, says the block is up to date and leaves the file as it is.

> [!SETUP]
>
> [S62. Test SSH Config With The Block](../common/setup/S62-test-ssh-config-with-the-block.md)

### 1. Run config

> [!WHY]
>
> Running `config` again must change nothing.

```powershell shell-windows
sshepherd config
```

> [!EXPECTED]
>
> One line: `the sshepherd block in `, then the full path of your `~/.ssh/config`, such as `C:\Users\` followed by your user name and `\.ssh\config`, then ` is already up to date`.

### 2. Check the test file is unchanged

> [!WHY]
>
> This checks `config` wrote nothing.

```powershell shell-windows
Get-Content "$HOME\.ssh\config"
```

```text expected-result __unverified__
# sshepherd: start of managed block
IdentityAgent //./pipe/openssh-ssh-agent
# sshepherd: end of managed block

Host sshepherd-test.invalid
    User sshepherd-test
```

> [!TEARDOWN]
>
> [T56. Test SSH Config](../common/teardown/T56-test-ssh-config.md)

> [!NEXT]
>
> [05. Update A Changed Block](05-update-a-changed-block.md)
