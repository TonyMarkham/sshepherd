# 17. Env

> [!PURPOSE]
>
> This feature's tests check that `sshepherd env` prints shell code that points `SSH_AUTH_SOCK` at the Windows agent only when it points somewhere else: that it says there is nothing to set otherwise, writes the line for the shell `--shell` names, refuses a shell it doesn't know, can start the agent first without mixing that into the code, and prints no code in Git Bash.
>
> [06. Git Bash Gets No Code](06-git-bash-gets-no-code.md) needs Git for Windows: skip it if you don't have it.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Nothing To Set In PowerShell](01-nothing-to-set.md) | With `SSH_AUTH_SOCK` unset, `env` says there is nothing to set, and prints no code. | All |
| [02. Point SSH_AUTH_SOCK At The Agent](02-point-ssh-auth-sock-at-the-agent.md) | With `SSH_AUTH_SOCK` naming another pipe, `env` prints the PowerShell line, and running it lets `ssh-add` reach the agent. | All |
| [03. Write The Fish Line](03-write-the-fish-line.md) | `env --shell fish` prints the line for fish. | All |
| [04. An Unknown Shell Is Refused](04-unknown-shell-is-refused.md) | `env --shell ksh` is refused, naming the shells it knows. | All |
| [05. Start The Agent First](05-start-the-agent-first.md) | `env --start` starts a stopped agent, saying so on standard error only. | All |
| [06. Git Bash Gets No Code](06-git-bash-gets-no-code.md) | In Git Bash, `env` prints no code, and notes that Git Bash's own `ssh` can't use the Windows agent. | All |

> [!NEXT]
>
> [01. Nothing To Set In PowerShell](01-nothing-to-set.md)
