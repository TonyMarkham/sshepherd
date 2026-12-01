# 03. Start And Stop

## Purpose

This feature's tests check that `sshepherd start` gets the agent running and
says where it is, that `sshepherd stop` stops it and says its keys are kept,
and that each says so when there is nothing to do. The
commands that refuse a stopped agent are checked in
[12. Refusals](../12-refusals/README.md).

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Start When Already Running](01-start-when-already-running.md) | `start` on a running agent says it is already running, with its pipe. | All |
| [02. Stop A Running Agent](02-stop-a-running-agent.md) | `stop` stops a running agent, says its keys are kept, and `status` shows it stopped. | All |
| [03. Stop When Already Stopped](03-stop-when-already-stopped.md) | `stop` on a stopped agent says it is already stopped, without needing administrator rights. | All |
| [04. Start A Stopped Agent](04-start-a-stopped-agent.md) | `start` starts a stopped agent without administrator rights, and the agent then accepts connections. | All |
| [05. Start Warns When ssh Uses Another Agent](05-start-warns-when-ssh-uses-another-agent.md) | `start` says how to fix it when `ssh` is pointed at a different agent. Not testable yet. | All |

## Order

### 1. Start When Already Running

Run [01. Start When Already Running](01-start-when-already-running.md) first: it
needs nothing stopped.

### 2. Stop A Running Agent

[02. Stop A Running Agent](02-stop-a-running-agent.md) comes next, and must pass
before the tests after it, because their Setup stops the agent with
`sshepherd stop --elevate`.

### 3. Stop When Already Stopped

[03. Stop When Already Stopped](03-stop-when-already-stopped.md) comes after
[02. Stop A Running Agent](02-stop-a-running-agent.md), which must have passed,
because its Setup stops the agent with `sshepherd stop --elevate`.

### 4. Start A Stopped Agent

[04. Start A Stopped Agent](04-start-a-stopped-agent.md) comes after
[02. Stop A Running Agent](02-stop-a-running-agent.md), which must have passed,
because its Setup stops the agent with `sshepherd stop --elevate`.

### 5. Start Warns When ssh Uses Another Agent

[05. Start Warns When ssh Uses Another Agent](05-start-warns-when-ssh-uses-another-agent.md)
comes last, after [02. Stop A Running Agent](02-stop-a-running-agent.md), which must
have passed, because its Setup stops the agent with `sshepherd stop --elevate`.

## Next

Start with [01. Start When Already Running](01-start-when-already-running.md).
