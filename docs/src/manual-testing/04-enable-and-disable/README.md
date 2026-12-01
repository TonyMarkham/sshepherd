# 04. Enable And Disable

## Purpose

This feature's tests check that `sshepherd disable` stops the agent from
starting while leaving a running agent running with its keys, that
`sshepherd enable` lets it start again without starting it or turning
autostart on, that each says so when there is nothing to change, and that
`sshepherd status` gives `sshepherd enable --elevate` as the next step for a
stopped, disabled agent. The commands that refuse a disabled agent are
checked in [12. Refusals](../12-refusals/README.md).

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Disable A Running Agent](01-disable-a-running-agent.md) | `disable` stops the agent from starting, leaves it running with its keys, and says `sshepherd stop` stops it. | All |
| [02. Report A Disabled Agent](02-report-a-disabled-agent.md) | `status` reports a stopped, disabled agent with `sshepherd enable --elevate` as the next step. | All |
| [03. Disable When Already Disabled](03-disable-when-already-disabled.md) | `disable` on a disabled agent says it is already disabled, without asking for administrator rights. | All |
| [04. Enable Leaves Autostart Alone](04-enable-leaves-autostart-alone.md) | `enable` lets a disabled agent start, without starting it or making it start at boot. | All |
| [05. Enable When Already Enabled](05-enable-when-already-enabled.md) | `enable` on an enabled agent says it is already enabled, without asking for administrator rights. | All |

## Order

### 1. Disable A Running Agent

Run [01. Disable A Running Agent](01-disable-a-running-agent.md) first. It must pass
before Report A Disabled Agent, Disable When Already Disabled and Enable
Leaves Autostart Alone, because their Setup disables the agent with
`sshepherd disable --elevate`.

### 2. Report A Disabled Agent

[02. Report A Disabled Agent](02-report-a-disabled-agent.md) comes next. It needs
Disable A Running Agent to have passed, and its Setup also stops the agent,
so [02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) must have
passed too.

### 3. Disable When Already Disabled

[03. Disable When Already Disabled](03-disable-when-already-disabled.md) comes next.
It needs Disable A Running Agent to have passed.

### 4. Enable Leaves Autostart Alone

[04. Enable Leaves Autostart Alone](04-enable-leaves-autostart-alone.md) comes next.
It needs Disable A Running Agent to have passed, and its Setup also stops the
agent, so [02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md)
must have passed too.

### 5. Enable When Already Enabled

Run [05. Enable When Already Enabled](05-enable-when-already-enabled.md) last. It
depends on nothing in this feature.

## Next

Start with [01. Disable A Running Agent](01-disable-a-running-agent.md).
