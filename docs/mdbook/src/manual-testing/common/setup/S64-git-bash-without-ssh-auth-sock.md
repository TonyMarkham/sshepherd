# S64. Git Bash Without SSH_AUTH_SOCK Setup

> [!PURPOSE]
>
> Opens a new Git Bash window, takes `SSH_AUTH_SOCK` out of it, and checks Git Bash marks itself with `MSYSTEM`.

### 1. Open a Git Bash window

> [!WHY]
>
> The test runs `sshepherd` in Git Bash, where Git for Windows' own `ssh` is the one on the path.

> [!EXPECTED]
>
> A new Git Bash window opens, with a `$` prompt.

### 2. Take SSH_AUTH_SOCK out of this window and show MSYSTEM

> [!WHY]
>
> The test starts with `SSH_AUTH_SOCK` unset, and `sshepherd` knows it is in Git Bash by `MSYSTEM`.

> [!NOTE]
>
> Run this in the Git Bash window, and keep it open until the teardown.
>
> On 64-bit Git for Windows, `MSYSTEM` is `MINGW64`.

```bash shell-windows
unset SSH_AUTH_SOCK
echo "MSYSTEM=$MSYSTEM SSH_AUTH_SOCK=$SSH_AUTH_SOCK"
```

> [!WARNING]
>
> If it prints `MSYSTEM=` with nothing after it, this is not a Git Bash window: close it, open Git Bash from the Start menu, and run this step again.

```text expected-result __unverified__
MSYSTEM=MINGW64 SSH_AUTH_SOCK=
```
