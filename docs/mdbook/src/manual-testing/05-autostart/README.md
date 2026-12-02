# 05. Autostart

> [!PURPOSE]
>
> This feature's tests check that `sshepherd autostart on` and `sshepherd autostart off` choose whether the agent starts by itself at boot or only when asked, without stopping a running agent; that each says so when it is already set that way; and that both refuse a disabled agent, naming `sshepherd enable --elevate`, rather than enabling it.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Turn Autostart Off](01-turn-autostart-off.md) | `autostart off` makes the agent start only when asked, and leaves it running. | All |
| [02. Autostart Already Off](02-autostart-already-off.md) | `autostart off`, when it is already off, says so without asking for administrator rights. | All |
| [03. Turn Autostart On](03-turn-autostart-on.md) | `autostart on` makes the agent start by itself at boot. | All |
| [04. Autostart Already On](04-autostart-already-on.md) | `autostart on`, when it is already on, says so without asking for administrator rights. | All |
| [05. Autostart Refuses A Disabled Agent](05-autostart-refuses-a-disabled-agent.md) | `autostart on` and `off` refuse a disabled agent, naming `sshepherd enable --elevate`, and leave it disabled. | All |

> [!NEXT]
>
> [01. Turn Autostart Off](01-turn-autostart-off.md)
