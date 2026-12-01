# 01. Status

## Purpose

This feature's test checks that `sshepherd status` reports, in one look, that
the agent is running, how it starts, the pipe it serves and which agent `ssh`
will use. The stopped report is checked in
[02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md), the
disabled reports in
[01. Disable A Running Agent](../04-enable-and-disable/01-disable-a-running-agent.md)
and [02. Report A Disabled Agent](../04-enable-and-disable/02-report-a-disabled-agent.md),
and reports of other agents in [14. Other Agents](../14-other-agents/README.md).

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Report A Running Agent](01-report-a-running-agent.md) | A running, automatic agent is reported with its pipe, and as the agent `ssh` uses. | All |

## Order

There is one test.

### 1. Report A Running Agent

Run [01. Report A Running Agent](01-report-a-running-agent.md) first in the section:
almost every later test depends on it.

## Next

Start with [01. Report A Running Agent](01-report-a-running-agent.md).
