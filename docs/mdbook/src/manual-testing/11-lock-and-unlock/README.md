# 11. Lock And Unlock

> [!PURPOSE]
>
> This feature's tests check `sshepherd keys lock` and `sshepherd keys unlock` on the Windows agent, which cannot be locked: it hangs up when asked.
>
> Both commands ask for their passphrase without showing it, `lock` twice and `unlock` once, then say plainly that the agent doesn't support locking.
>
> `lock` refuses an empty passphrase, or two that differ, before sending anything.
>
> Both refuse at once when there is no terminal to ask at.
>
> Locking a stopped or disabled agent is checked in [01. Commands Refuse A Stopped Agent](../12-refusals/01-commands-refuse-a-stopped-agent.md) and [02. Commands Refuse A Disabled Agent](../12-refusals/02-commands-refuse-a-disabled-agent.md).

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Lock Is Unsupported](01-lock-is-unsupported.md) | `keys lock` asks twice, then says the agent doesn't support locking, and the agent keeps working. Step 2 can't pass yet. | All |
| [02. Lock Refuses An Empty Passphrase](02-lock-refuses-an-empty-passphrase.md) | An empty passphrase is refused, and the agent is not locked. Step 2 can't pass yet. | All |
| [03. Lock Refuses Differing Passphrases](03-lock-refuses-differing-passphrases.md) | Two passphrases that differ are refused, and the agent is not locked. Step 2 can't pass yet. | All |
| [04. Unlock Is Unsupported](04-unlock-is-unsupported.md) | `keys unlock` asks once, then says the agent doesn't support locking. Step 2 can't pass yet. | All |
| [05. Lock And Unlock Refuse Without A Terminal](05-lock-and-unlock-refuse-without-a-terminal.md) | With no terminal, both refuse at once without asking. | All |

> [!NEXT]
>
> [01. Lock Is Unsupported](01-lock-is-unsupported.md)
