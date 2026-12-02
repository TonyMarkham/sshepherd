# 02. Show The Version

> [!PURPOSE]
>
> `sshepherd --version` prints sshepherd's name and version on standard output.

> [!SETUP]
>
> [S01. Alias](../common/setup/S01-alias.md)

### 1. Show the version

> [!WHY]
>
> This checks that `--version` names the program and the version under test.

```powershell shell-windows
sshepherd --version
```

> [!NOTE]
>
> The version is the one in the workspace's `Cargo.toml`, so it changes when the project's version does.

```text expected-result
sshepherd 0.1.0
```

### 2. Check the version is on standard output

> [!WHY]
>
> This checks that the version is written to standard output, not standard error.

```powershell shell-windows
sshepherd --version 2>$null
```

```text expected-result
sshepherd 0.1.0
```

> [!TEARDOWN]
>
> No teardown is needed.

> [!NEXT]
>
> [03. An Unknown Command Is Named](03-unknown-command-is-named.md)
