# 03. Write The Fish Line

> [!PURPOSE]
>
> `sshepherd env --shell fish`, with `SSH_AUTH_SOCK` naming another pipe, prints the line that sets it in fish, with each backslash doubled.

> [!SETUP]
>
> [S57. Unset SSH_AUTH_SOCK And Free Test Pipe](../common/setup/S57-unset-ssh-auth-sock-and-free-test-pipe.md)

### 1. Point ssh in this console at another pipe

> [!WHY]
>
> `env` prints code only when `SSH_AUTH_SOCK` points somewhere else.

```powershell shell-windows
$env:SSH_AUTH_SOCK = '\\.\pipe\sshepherd-test-nothing'
```

```text expected-result __unverified__
```

### 2. Run env for fish

> [!WHY]
>
> fish reads a backslash inside single quotes as an escape, so each one is doubled.

```powershell shell-windows
sshepherd env --shell fish
```

```text expected-result __unverified__
set -gx SSH_AUTH_SOCK '\\\\.\\pipe\\openssh-ssh-agent'
```

> [!TEARDOWN]
>
> [T53. Unset SSH_AUTH_SOCK And Free Test Pipe](../common/teardown/T53-unset-ssh-auth-sock-and-free-test-pipe.md)

> [!NEXT]
>
> [04. An Unknown Shell Is Refused](04-unknown-shell-is-refused.md)
