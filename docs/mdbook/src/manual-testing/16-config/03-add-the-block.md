# 03. Add The Block

> [!PURPOSE]
>
> `sshepherd config`, when `SSH_AUTH_SOCK` points `ssh` at another pipe, adds its block at the top of `~/.ssh/config`, after which `ssh` looks for the Windows agent.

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

### 2. Add the block

> [!WHY]
>
> The block's `IdentityAgent` line comes before `SSH_AUTH_SOCK` for `ssh`, so it fixes where `ssh` looks.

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
> The last is `added the sshepherd block to ` followed by the same path as the first line.

### 3. Check the block is at the top of the file

> [!WHY]
>
> `ssh` uses the first value it reads for each setting, so the block must come before every line of the test's own, which are unchanged after one empty line.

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

### 4. Check where ssh now looks

> [!WHY]
>
> This checks `ssh` reads the block's line, even with `SSH_AUTH_SOCK` still set.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent'
```

```text expected-result __unverified__
identityagent //./pipe/openssh-ssh-agent
```

### 5. Check status says ssh uses the Windows agent

> [!WHY]
>
> This checks `sshepherd` agrees that `ssh` now finds the agent it manages.

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> There is no `warning:` line, because `ssh` uses the agent sshepherd manages.

```text expected-result __unverified__
running (automatic) at \\.\pipe\openssh-ssh-agent
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

> [!TEARDOWN]
>
> [T56. Test SSH Config](../common/teardown/T56-test-ssh-config.md)

> [!NEXT]
>
> [04. Block Already Up To Date](04-block-already-up-to-date.md)
