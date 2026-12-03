# 03. Find Pageant

> [!PURPOSE]
>
> `sshepherd status` finds PuTTY's Pageant by its pipe, `\\.\pipe\pageant.` followed by your user name and a hash, and lists it with an `also found:` line, while still saying `ssh` uses the Windows service, with no warning.

> [!SETUP]
>
> [S52. Ordinary Console](../common/setup/S52-ordinary-console.md)

### 1. Start Pageant

> [!WHY]
>
> The test needs Pageant serving its pipe.

```powershell shell-windows
& "$env:ProgramFiles\PuTTY\pageant.exe"
```

> [!EXPECTED]
>
> Pageant's icon appears in the notification area, and the console is free again at once.

### 2. Confirm Pageant's pipe with Windows

> [!WHY]
>
> Step 3 is checked against the pipe Windows lists.

```powershell shell-windows
(Get-ChildItem \\.\pipe\ | Where-Object Name -like 'pageant*').Name
```

```text expected-result __unverified__
pageant.tony.434cad1e953290aa16c2afd739e94ac8f9ec415f292bfefdbe58152b304deadb
```

### 3. Run status

> [!WHY]
>
> `ssh` still uses the Windows service, so Pageant is only also found.

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> There is no `warning:` line, because `ssh` still uses the Windows service, and no `next:` line.

```text expected-result __unverified__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Pageant at \\.\pipe\pageant.tony.434cad1e953290aa16c2afd739e94ac8f9ec415f292bfefdbe58152b304deadb
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

### 4. Check every line is on standard output

> [!WHY]
>
> `2>$null` hides only what goes to standard error.

```powershell shell-windows
sshepherd status 2>$null
```

```text expected-result __unverified__
running (automatic) at \\.\pipe\openssh-ssh-agent
also found: Pageant at \\.\pipe\pageant.tony.434cad1e953290aa16c2afd739e94ac8f9ec415f292bfefdbe58152b304deadb
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

> [!TEARDOWN]
>
> [T51. Pageant Not Running](../common/teardown/T51-pageant-not-running.md)

> [!NEXT]
>
> [04. Pageant In Use](04-pageant-in-use.md)
