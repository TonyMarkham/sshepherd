# 01. Sudo-Env Is Not Needed

> [!PURPOSE]
>
> `sshepherd sudo-env`, with or without `--install`, says it isn't needed on Windows, changes nothing, and exits with 0.

> [!SETUP]
>
> [S52. Ordinary Console](../common/setup/S52-ordinary-console.md)

### 1. Run sudo-env

> [!WHY]
>
> On Windows, an elevated process reaches the same agent pipe, so there is nothing for `sudo-env` to do.

```powershell shell-windows
sshepherd sudo-env; "exit code $LASTEXITCODE"
```

```text expected-result __unverified__
sudo-env isn't needed here: an elevated process uses the same SSH agent
exit code 0
```

### 2. Run sudo-env with install

> [!WHY]
>
> `--install` must not change anything either, nor ask for administrator rights.

```powershell shell-windows
sshepherd sudo-env --install; "exit code $LASTEXITCODE"
```

> [!NOTE]
>
> No UAC prompt appears.

```text expected-result __unverified__
sudo-env isn't needed here: an elevated process uses the same SSH agent
exit code 0
```

> [!TEARDOWN]
>
> [T47. Ordinary Console](../common/teardown/T47-ordinary-console.md)

> [!NEXT]
>
> [Manual Testing](../README.md)
