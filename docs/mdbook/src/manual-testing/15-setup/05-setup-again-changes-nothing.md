# 05. Setup Again Changes Nothing

> [!PURPOSE]
>
> `sshepherd setup --elevate`, when every change is already in place, says so for each change, shows no UAC prompt, and exits with 0.

> [!SETUP]
>
> [S60. Recorded Service Settings And Setup Done](../common/setup/S60-recorded-service-settings-and-setup-done.md)

### 1. Run setup with elevate again

> [!WHY]
>
> Running `setup` again must be harmless, and must not ask for administrator rights it doesn't need.

```powershell shell-windows
sshepherd setup --elevate; "exit code $LASTEXITCODE"
```

> [!NOTE]
>
> No UAC prompt appears.

```text expected-result __unverified__
already in place: enable the SSH agent
already in place: start the SSH agent at boot
already in place: let you stop the SSH agent without administrator rights
exit code 0
```

> [!TEARDOWN]
>
> [T55. Recorded Service Settings](../common/teardown/T55-recorded-service-settings.md)

> [!NEXT]
>
> [16. Config](../16-config/README.md)
