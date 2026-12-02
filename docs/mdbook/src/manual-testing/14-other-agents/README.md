# 14. Other Agents

> [!PURPOSE]
>
> This feature's tests check that `sshepherd status` finds the SSH agents other than the Windows service, names each with an `also found:` line, names the agent `ssh` will use with the `ssh uses:` line, and warns on standard error when `ssh` uses an agent sshepherd doesn't manage.
>
> Each test runs with one other program: Git for Windows' `ssh-agent`, PuTTY's Pageant, 1Password or Bitwarden, or with `SSH_AUTH_SOCK` pointing at a pipe nobody serves.
>
> These tests are optional: run each one whose program you have, and skip the rest.
>
> [05. SSH_AUTH_SOCK Points At Nothing](05-ssh-auth-sock-points-at-nothing.md) needs no other program, so run it on every machine.
>
> The [other-agent detection definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-other-agent-detection) leaves some results open, and these tests check what the code does in those places: it says `status` shows a conflict "with its fix", but the warning it words names no fix; it says each agent is reported with whether it answers, but no line shows that, and agents that don't answer are left out; and it gives no wording for `ssh` pointing at an agent that isn't there.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Git For Windows Agent In Use](01-git-for-windows-agent-in-use.md) | In Git Bash, where `SSH_AUTH_SOCK` names Git's agent, `status` says `ssh` uses it and warns. | All |
| [02. Git For Windows Agent Not In Use](02-git-for-windows-agent-not-in-use.md) | In PowerShell, Git's running agent is listed as also found, and `ssh` uses the Windows service. | All |
| [03. Find Pageant](03-find-pageant.md) | Pageant's pipe is listed as also found, while `ssh` uses the Windows service. | All |
| [04. Pageant In Use](04-pageant-in-use.md) | Once `IdentityAgent` points at Pageant, `status` says `ssh` uses it and warns. | All |
| [05. SSH_AUTH_SOCK Points At Nothing](05-ssh-auth-sock-points-at-nothing.md) | With `SSH_AUTH_SOCK` naming a pipe nobody serves, `status` names no agent for `ssh`. | All |
| [06. 1Password Or Bitwarden In Use](06-one-password-or-bitwarden-in-use.md) | With the Windows agent stopped and disabled, 1Password's or Bitwarden's agent on the Windows pipe is named, and `ssh` uses it. | All |

> [!NEXT]
>
> [01. Git For Windows Agent In Use](01-git-for-windows-agent-in-use.md)
