# 06. 1Password Or Bitwarden In Use

> [!PURPOSE]
>
> `sshepherd status`, while 1Password's or Bitwarden's SSH agent serves the Windows agent's pipe, names that app as the program on the pipe, says `ssh` uses it, and warns on standard error that `ssh` uses an agent sshepherd doesn't manage.

> [!SETUP]
>
> [S58. Stopped Disabled Agent And App Agent](../common/setup/S58-stopped-disabled-agent-and-app-agent.md)

### 1. Run status

> [!WHY]
>
> These apps can serve the pipe only while the Windows agent is stopped and disabled, so `status` also reports that, with its next step.

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> With 1Password:

```text expected-result __unverified__
stopped (disabled)
also found: 1Password at \\.\pipe\openssh-ssh-agent
ssh uses: 1Password at \\.\pipe\openssh-ssh-agent
warning: ssh uses 1Password, not the agent sshepherd manages
next: run `sshepherd enable --elevate`
```

> [!NOTE]
>
> With Bitwarden:

```text expected-result __unverified__
stopped (disabled)
also found: Bitwarden at \\.\pipe\openssh-ssh-agent
ssh uses: Bitwarden at \\.\pipe\openssh-ssh-agent
warning: ssh uses Bitwarden, not the agent sshepherd manages
next: run `sshepherd enable --elevate`
```

### 2. Check the warning is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so a `warning:` line there does not show.

> [!NOTE]
>
> The definition says a conflict is shown "with its fix", but the warning it words names no fix.
>
> This test checks the worded warning; the fix is an open question in the definition, not a failure here.

```powershell shell-windows
sshepherd status 2>$null
```

> [!NOTE]
>
> The `warning:` line is gone.
>
> With 1Password:

```text expected-result __unverified__
stopped (disabled)
also found: 1Password at \\.\pipe\openssh-ssh-agent
ssh uses: 1Password at \\.\pipe\openssh-ssh-agent
next: run `sshepherd enable --elevate`
```

> [!NOTE]
>
> With Bitwarden:

```text expected-result __unverified__
stopped (disabled)
also found: Bitwarden at \\.\pipe\openssh-ssh-agent
ssh uses: Bitwarden at \\.\pipe\openssh-ssh-agent
next: run `sshepherd enable --elevate`
```

### 3. Confirm the app's agent is untouched

> [!WHY]
>
> `ssh-add` reaches the app's agent through the pipe.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> `ssh-add` answers from the app's agent: it lists the keys the app offers, or says the agent has no identities.
>
> It does not fail to connect.

> [!TEARDOWN]
>
> [T54. Stopped Disabled Agent And App Agent](../common/teardown/T54-stopped-disabled-agent-and-app-agent.md)

> [!NEXT]
>
> [Manual Testing](../README.md)
