# 04. Pageant In Use

> [!PURPOSE]
>
> `sshepherd status`, once `ssh`'s `IdentityAgent` setting points at PuTTY's Pageant, says `ssh` uses Pageant and warns on standard error that `ssh` uses an agent sshepherd doesn't manage.

> [!SETUP]
>
> [S56. Backed-Up SSH Config And Pageant Not Running](../common/setup/S56-backed-up-ssh-config-and-pageant-not-running.md)

### 1. Start Pageant with an OpenSSH config file

> [!WHY]
>
> Pageant writes the `IdentityAgent` line that points `ssh` at its pipe into the file named.

```powershell shell-windows
& "$env:ProgramFiles\PuTTY\pageant.exe" --openssh-config "$HOME\.ssh\sshepherd-test-pageant.conf"
```

> [!EXPECTED]
>
> Pageant's icon appears in the notification area, and the console is free again at once.

### 2. Show Pageant's config file

> [!WHY]
>
> This checks Pageant wrote its `IdentityAgent` line.

> [!NOTE]
>
> Pageant may take a moment to write the file: if `Get-Content` says the file is not there, wait a moment and run this again.
>
> Do not run step 1 again.

```powershell shell-windows
Get-Content "$HOME\.ssh\sshepherd-test-pageant.conf"
```

```text expected-result __unverified__
IdentityAgent "//./pipe/pageant.tony.434cad1e953290aa16c2afd739e94ac8f9ec415f292bfefdbe58152b304deadb"
```

### 3. Confirm Pageant's pipe with Windows

> [!WHY]
>
> Steps 5 and 6 are checked against the pipe Windows lists.

```powershell shell-windows
(Get-ChildItem \\.\pipe\ | Where-Object Name -like 'pageant*').Name
```

```text expected-result __unverified__
pageant.tony.434cad1e953290aa16c2afd739e94ac8f9ec415f292bfefdbe58152b304deadb
```

### 4. Point ssh at Pageant

> [!WHY]
>
> An `Include` of Pageant's file at the very top of `~/.ssh/config` makes its `IdentityAgent` line apply to every host.

> [!CAUTION]
>
> This changes `~/.ssh/config`, so every `ssh` and `git` connection uses Pageant's keys instead of the Windows agent's until the teardown puts the file back as the setup recorded it.

```powershell shell-windows
& {
    $config = "$HOME\.ssh\config"
    $old = if (Test-Path $config) { Get-Content $config -Raw } else { '' }
    "Include sshepherd-test-pageant.conf`n$old" | Set-Content $config -NoNewline
    Get-Content $config -TotalCount 1
}
```

```text expected-result __unverified__
Include sshepherd-test-pageant.conf
```

### 5. Confirm ssh now looks at Pageant's pipe

> [!WHY]
>
> sshepherd asks Windows' own `ssh` which agent it uses, and compares the answer with the pipe.

> [!NOTE]
>
> If the pipe's name it prints differs from step 3, for example with single backslashes, note it, because `status` compares the two.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent'
```

```text expected-result __unverified__
identityagent //./pipe/pageant.tony.434cad1e953290aa16c2afd739e94ac8f9ec415f292bfefdbe58152b304deadb
```

### 6. Run status

> [!WHY]
>
> With `ssh` pointing at Pageant, `status` should say so and warn.

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> The `ssh uses:` and `warning:` lines depend on step 5, whose result is unverified.
>
> They print only if `ssh` names Pageant's pipe as step 3 listed it.

> [!WARNING]
>
> If step 5 printed the pipe's name differently, for example with single backslashes, neither line prints: note that in your report.

```text expected-result __unverified__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Pageant at \\.\pipe\pageant.tony.434cad1e953290aa16c2afd739e94ac8f9ec415f292bfefdbe58152b304deadb
ssh uses: Pageant at \\.\pipe\pageant.tony.434cad1e953290aa16c2afd739e94ac8f9ec415f292bfefdbe58152b304deadb
warning: ssh uses Pageant, not the agent sshepherd manages
```

### 7. Check the warning is on standard error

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

```text expected-result __unverified__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Pageant at \\.\pipe\pageant.tony.434cad1e953290aa16c2afd739e94ac8f9ec415f292bfefdbe58152b304deadb
ssh uses: Pageant at \\.\pipe\pageant.tony.434cad1e953290aa16c2afd739e94ac8f9ec415f292bfefdbe58152b304deadb
```

> [!TEARDOWN]
>
> [T52. Backed-Up SSH Config And Pageant Not Running](../common/teardown/T52-backed-up-ssh-config-and-pageant-not-running.md)

> [!NEXT]
>
> [05. SSH_AUTH_SOCK Points At Nothing](05-ssh-auth-sock-points-at-nothing.md)
