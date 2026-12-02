# 04. Enable And Disable

> [!PURPOSE]
>
> This feature's tests check that `sshepherd disable` stops the agent from starting while leaving a running agent running with its keys, that `sshepherd enable` lets it start again without starting it or turning autostart on, that each says so when there is nothing to change, and that `sshepherd status` gives `sshepherd enable --elevate` as the next step for a stopped, disabled agent.
>
> The commands that refuse a disabled agent are checked in [12. Refusals](../12-refusals/README.md).

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Disable A Running Agent](01-disable-a-running-agent.md) | `disable` stops the agent from starting, leaves it running with its keys, and says `sshepherd stop` stops it. | All |
| [02. Report A Disabled Agent](02-report-a-disabled-agent.md) | `status` reports a stopped, disabled agent with `sshepherd enable --elevate` as the next step. | All |
| [03. Disable When Already Disabled](03-disable-when-already-disabled.md) | `disable` on a disabled agent says it is already disabled, without asking for administrator rights. | All |
| [04. Enable Leaves Autostart Alone](04-enable-leaves-autostart-alone.md) | `enable` lets a disabled agent start, without starting it or making it start at boot. | All |
| [05. Enable When Already Enabled](05-enable-when-already-enabled.md) | `enable` on an enabled agent says it is already enabled, without asking for administrator rights. | All |

> [!NEXT]
>
> [01. Disable A Running Agent](01-disable-a-running-agent.md)
