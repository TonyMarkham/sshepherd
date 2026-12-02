# Unset SSH_AUTH_SOCK And Free Test Pipe Teardown

> [!PURPOSE]
>
> Takes `SSH_AUTH_SOCK` out of this console again, as the setup recorded it.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Take SSH_AUTH_SOCK out of this console

> [!WHY]
>
> The test pointed `SSH_AUTH_SOCK` at a pipe nobody serves.

```powershell shell-windows
Remove-Item Env:SSH_AUTH_SOCK -ErrorAction SilentlyContinue
"SSH_AUTH_SOCK=$env:SSH_AUTH_SOCK"
```

```text expected-result __unverified__
SSH_AUTH_SOCK=
```
