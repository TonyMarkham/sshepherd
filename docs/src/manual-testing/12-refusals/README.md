# 12. Refusals

## Purpose

This feature's tests check that every command that needs a usable agent checks
it first, and refuses a stopped or disabled agent before doing anything else:
before asking for a passphrase, making a file or changing the service. Each
refusal names the command that makes the agent usable, `sshepherd start` for a
stopped agent and `sshepherd enable --elevate` for a disabled one.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Commands Refuse A Stopped Agent](01-commands-refuse-a-stopped-agent.md) | `keys add`, `keys remove --all`, `keys lock`, `keys unlock` and `keys add-new` refuse a stopped agent, naming `sshepherd start`. | All |
| [02. Commands Refuse A Disabled Agent](02-commands-refuse-a-disabled-agent.md) | `start`, `autostart on` and the same key commands refuse a stopped, disabled agent, naming `sshepherd enable --elevate`. | All |

## Order

Neither test depends on the other. Both run commands from earlier features:
`start` and `autostart` from [03. Start And Stop](../03-start-and-stop/README.md) and
[05. Autostart](../05-autostart/README.md), and the key commands from
[08. Add Keys](../08-add-keys/README.md), [09. Add A New Key](../09-add-new-key/README.md),
[10. Remove Keys](../10-remove-keys/README.md) and
[11. Lock And Unlock](../11-lock-and-unlock/README.md).

### 1. Commands Refuse A Stopped Agent

Run [01. Commands Refuse A Stopped Agent](01-commands-refuse-a-stopped-agent.md)
first. It stops the agent in its Setup, so it needs
[02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) to have
passed.

### 2. Commands Refuse A Disabled Agent

[02. Commands Refuse A Disabled Agent](02-commands-refuse-a-disabled-agent.md) comes
next. It also disables the agent in its Setup, so it needs
[01. Disable A Running Agent](../04-enable-and-disable/01-disable-a-running-agent.md) to
have passed too.

## Next

Start with [01. Commands Refuse A Stopped Agent](01-commands-refuse-a-stopped-agent.md).
