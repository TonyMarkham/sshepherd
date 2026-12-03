# S60. Recorded Service Settings And Setup Done Setup

> [!PURPOSE]
>
> Checks the console is not elevated, records the agent's startup type and who may control it, then runs `sshepherd setup --elevate`, so a test starts from a machine `setup` has set up.

### 1. Check this console is not elevated

> [!WHY]
>
> The tests run from an ordinary console, one opened without **Run as administrator**.

```powershell shell-windows
([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
```

> [!WARNING]
>
> If it prints `True`, close this console, open an ordinary one, and start this setup again.
>
> Do not go on until it prints `False`.

```text expected-result __unverified__
False
```

### 2. Let this console run the build as sshepherd

> [!WHY]
>
> The rest of this setup and the test type `sshepherd`, which a new console does not know.

> [!NOTE]
>
> Run this at the root of the sshepherd repository, the folder you built in [00. Before You Start](../../00-before-you-start/00-before-you-start.md).

```powershell shell-windows
Set-Alias sshepherd (Resolve-Path .\target\release\sshepherd.exe)
```

> [!WARNING]
>
> If it prints an error, this console is not at the root of the repository: change to it, then run this step again.

```text expected-result __unverified__
```

### 3. Check the agent's permissions don't name your account

> [!WHY]
>
> Step 5 expects `setup` to have to give your account the right to stop the agent.

```powershell shell-windows
((sc.exe sdshow ssh-agent) -join '') -like "*;;;$([Security.Principal.WindowsIdentity]::GetCurrent().User.Value))*"
```

> [!WARNING]
>
> If it prints `True`, the agent's permissions already name your account, such as from an earlier `sshepherd setup`: in step 5, the last two lines are one `already in place:` line instead.
>
> Note this in your report, and go on.

```text expected-result __unverified__
False
```

### 4. Record the agent's startup type and permissions

> [!WHY]
>
> The teardown puts both back from this record, and checks the permissions against it.

> [!NOTE]
>
> This stops with an error, and records nothing, if a record from an earlier run is still there.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-setup.txt"
    if (Test-Path $record) { throw "a record from an earlier run of a setup test is left; run the T55. Recorded Service Settings Teardown first" }
    $line = "$(sc.exe qc ssh-agent | Select-String 'START_TYPE')"
    $start = switch -Regex ($line) {
        'DELAYED' { 'delayed-auto'; break }
        'AUTO_START' { 'auto'; break }
        'DEMAND_START' { 'demand'; break }
        'DISABLED' { 'disabled'; break }
    }
    $descriptor = (sc.exe sdshow ssh-agent) -join ''
    if (-not $start -or $descriptor -notmatch 'D:.*?(?=S:|$)') { throw "could not read the agent's startup type or permissions, so nothing was recorded" }
    "start $start", "dacl $($Matches[0])" | Set-Content $record
    Get-Content $record
}
```

> [!WARNING]
>
> If it stopped because a record is there, run the [T55. Recorded Service Settings Teardown](../teardown/T55-recorded-service-settings.md), then start this setup again.

> [!EXPECTED]
>
> Two lines.
>
> The first is `start auto`, or `start delayed-auto` if the agent is set to start at boot with a delay.
>
> The second is `dacl ` followed by the agent's permissions, which start `D:(A;;` and hold no spaces.

### 5. Run setup

> [!WHY]
>
> The tests start from a machine `setup` has set up.

> [!CAUTION]
>
> This gives your account the right to stop the agent without administrator rights, until the teardown takes it away.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: do not go on, and go straight to the teardown.

> [!NOTE]
>
> Run this in your test console: `--elevate` shows a UAC prompt, so approve it.

```powershell shell-windows
sshepherd setup --elevate
```

```text expected-result __unverified__
already in place: enable the SSH agent
already in place: start the SSH agent at boot
will change: let you stop the SSH agent without administrator rights
changed: let you stop the SSH agent without administrator rights
```

### 6. Confirm the agent's permissions name your account

> [!WHY]
>
> This checks `setup` gave your account the rights to query, start and stop the agent.

```powershell shell-windows
((sc.exe sdshow ssh-agent) -join '') -like "*(A;;CCLCRPWP;;;$([Security.Principal.WindowsIdentity]::GetCurrent().User.Value))*"
```

```text expected-result __unverified__
True
```
