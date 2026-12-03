# 06. Git Bash Gets No Code

> [!PURPOSE]
>
> `sshepherd env` in Git Bash, with `SSH_AUTH_SOCK` unset, prints no code, and says on standard error that there is nothing to set and that Git Bash's own `ssh` can't use the Windows agent.

> [!NOTE]
>
> The test runs in Git Bash, which comes with Git for Windows.
>
> If you don't have Git for Windows, skip this test: go straight to [18. Sudo-Env](../18-sudo-env/README.md).

> [!SETUP]
>
> [S64. Git Bash Without SSH_AUTH_SOCK](../common/setup/S64-git-bash-without-ssh-auth-sock.md)

### 1. Run env in Git Bash

> [!WHY]
>
> Git Bash's own `ssh` speaks only Unix sockets, so pointing `SSH_AUTH_SOCK` at the Windows pipe would break it.

> [!NOTE]
>
> In the Git Bash window the setup opened, change to the root of the sshepherd repository, then run the build under test by its path.
>
> `/d/git/sshepherd` is an example: use the path of your own copy.

```bash shell-windows
cd /d/git/sshepherd
./target/release/sshepherd.exe env
```

```text expected-result __unverified__
nothing to set: ssh finds the SSH agent without SSH_AUTH_SOCK
note: Git Bash's own ssh can't use the Windows SSH agent
```

### 2. Check nothing reaches standard output

> [!WHY]
>
> `2>/dev/null` hides what goes to standard error, so `eval "$(sshepherd env)"` would run nothing.

> [!NOTE]
>
> Run this in the same Git Bash window.

```bash shell-windows
./target/release/sshepherd.exe env 2>/dev/null
```

```text expected-result __unverified__
```

> [!TEARDOWN]
>
> [T57. Git Bash Without SSH_AUTH_SOCK](../common/teardown/T57-git-bash-without-ssh-auth-sock.md)

> [!NEXT]
>
> [18. Sudo-Env](../18-sudo-env/README.md)
