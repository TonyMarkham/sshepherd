# 12. Refusals

> [!PURPOSE]
>
> This feature's tests check that every command that needs a usable agent checks it first, and refuses a stopped or disabled agent before doing anything else: before asking for a passphrase, making a file or changing the service.
>
> Each refusal names the command that makes the agent usable, `sshepherd start` for a stopped agent and `sshepherd enable --elevate` for a disabled one.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Commands Refuse A Stopped Agent](01-commands-refuse-a-stopped-agent.md) | `keys add`, `keys remove --all`, `keys lock`, `keys unlock` and `keys add-new` refuse a stopped agent, naming `sshepherd start`. | All |
| [02. Commands Refuse A Disabled Agent](02-commands-refuse-a-disabled-agent.md) | `start`, `autostart on` and the same key commands refuse a stopped, disabled agent, naming `sshepherd enable --elevate`. | All |

> [!NEXT]
>
> [01. Commands Refuse A Stopped Agent](01-commands-refuse-a-stopped-agent.md)
