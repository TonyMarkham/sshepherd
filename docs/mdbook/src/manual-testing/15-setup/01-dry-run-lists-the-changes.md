# 01. Dry Run Lists The Changes

> [!PURPOSE]
>
> `sshepherd setup --dry-run` lists the three changes `setup` makes, and changes nothing, without needing administrator rights.

> [!SETUP]
>
> [S59. Recorded Service Settings And Disabled Agent](../common/setup/S59-recorded-service-settings-and-disabled-agent.md)

### 1. List the changes

> [!WHY]
>
> The setup disabled the agent, so all three changes have something to do.

```powershell shell-windows
sshepherd setup --dry-run
```

> [!NOTE]
>
> No UAC prompt appears.

```text expected-result __unverified__
will change: enable the SSH agent
will change: start the SSH agent at boot
will change: let you stop the SSH agent without administrator rights
nothing changed, because of --dry-run
```

### 2. Confirm with Windows that the startup type is unchanged

> [!WHY]
>
> This checks the dry run left the agent disabled, as the setup left it.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running  Disabled
```

### 3. Confirm with Windows that who may control the agent is unchanged

> [!WHY]
>
> This checks the dry run did not change the service's permissions, by comparing them with what the setup recorded.

```powershell shell-windows
& {
    $recorded = (Get-Content "$env:TEMP\sshepherd-test-setup.txt" | Where-Object { $_ -like 'dacl *' }) -replace '^dacl ', ''
    $now = (sc.exe sdshow ssh-agent) -join ''
    if ($now -match 'D:.*?(?=S:|$)') { $Matches[0] -eq $recorded } else { $false }
}
```

```text expected-result __unverified__
True
```

> [!TEARDOWN]
>
> [T55. Recorded Service Settings](../common/teardown/T55-recorded-service-settings.md)

> [!NEXT]
>
> [02. Refuse Without Elevate](02-refuse-without-elevate.md)
