# 02. Dry Run Shows The Block

> [!PURPOSE]
>
> `sshepherd config --dry-run`, when `SSH_AUTH_SOCK` points `ssh` at another pipe, shows the block it would add and leaves `~/.ssh/config` as it is.

> [!SETUP]
>
> [S61. Test SSH Config](../common/setup/S61-test-ssh-config.md)

### 1. Point ssh in this console at another pipe

> [!WHY]
>
> Nothing serves this pipe, so `ssh` in this console will not find the Windows agent.

```powershell shell-windows
$env:SSH_AUTH_SOCK = '\\.\pipe\sshepherd-test-nothing'
```

```text expected-result __unverified__
```

### 2. Show the block without writing it

> [!WHY]
>
> `--dry-run` shows what `config` would write, so you can check it first.

```powershell shell-windows
sshepherd config --dry-run
```

> [!EXPECTED]
>
> Five lines.
>
> The first is the full path of your `~/.ssh/config`, such as `C:\Users\` followed by your user name and `\.ssh\config`, then ` gets this block:`.
>
> The next three are indented by two spaces: `# sshepherd: start of managed block`, `IdentityAgent //./pipe/openssh-ssh-agent` and `# sshepherd: end of managed block`.
>
> The last is `nothing written, because of --dry-run`.

### 3. Check the test file is unchanged

> [!WHY]
>
> This checks `--dry-run` wrote nothing.

```powershell shell-windows
Get-Content "$HOME\.ssh\config"
```

```text expected-result __unverified__
Host sshepherd-test.invalid
    User sshepherd-test
```

> [!TEARDOWN]
>
> [T56. Test SSH Config](../common/teardown/T56-test-ssh-config.md)

> [!NEXT]
>
> [03. Add The Block](03-add-the-block.md)
