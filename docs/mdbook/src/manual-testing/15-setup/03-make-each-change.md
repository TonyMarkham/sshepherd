# 03. Make Each Change

> [!PURPOSE]
>
> `sshepherd setup --elevate`, from an ordinary console, lists the changes, asks for administrator rights once through the UAC prompt, then makes each change and says so in the same console.

> [!SETUP]
>
> [S59. Recorded Service Settings And Disabled Agent](../common/setup/S59-recorded-service-settings-and-disabled-agent.md)

### 1. Run setup with elevate

> [!WHY]
>
> This is how you set a machine up once, so that later commands need no administrator rights.

> [!WARNING]
>
> If you decline the UAC prompt, sshepherd prints `the administrator prompt was declined`, with a code location in square brackets, after the three `will change:` lines, and changes nothing: run this step again, and approve the prompt.

> [!NOTE]
>
> Run this in your test console: `--elevate` shows a UAC prompt, so approve it.

```powershell shell-windows
sshepherd setup --elevate
```

> [!NOTE]
>
> The three `will change:` lines appear before the UAC prompt, and the three `changed:` lines in this console once you approve it.
>
> No other console window opens, not even briefly.

```text expected-result __unverified__
will change: enable the SSH agent
will change: start the SSH agent at boot
will change: let you stop the SSH agent without administrator rights
changed: enable the SSH agent
changed: start the SSH agent at boot
changed: let you stop the SSH agent without administrator rights
```

### 2. Confirm with Windows that the agent starts at boot

> [!WHY]
>
> This checks the first two changes: the agent is enabled and starts at boot.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```

### 3. Confirm with Windows that you may stop the agent

> [!WHY]
>
> This checks the third change: the service's permissions now give your own account the right to query, start and stop it.

```powershell shell-windows
((sc.exe sdshow ssh-agent) -join '') -like "*(A;;CCLCRPWP;;;$([Security.Principal.WindowsIdentity]::GetCurrent().User.Value))*"
```

```text expected-result __unverified__
True
```

> [!TEARDOWN]
>
> [T55. Recorded Service Settings](../common/teardown/T55-recorded-service-settings.md)

> [!NEXT]
>
> [04. Stop And Start Without Elevate](04-stop-and-start-without-elevate.md)
