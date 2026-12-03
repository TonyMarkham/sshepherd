# 18. Sudo-Env

> [!PURPOSE]
>
> This feature's test checks that `sshepherd sudo-env` says it isn't needed on Windows, where an elevated process uses the same SSH agent, whatever its flags.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Sudo-Env Is Not Needed](01-sudo-env-is-not-needed.md) | `sudo-env` and `sudo-env --install` each say it isn't needed, and exit with 0. | All |

> [!NEXT]
>
> [01. Sudo-Env Is Not Needed](01-sudo-env-is-not-needed.md)
