# 14. Other Agents

> [!NOTE]
>
> These tests are optional: run each one whose program you have, and skip the
> rest. [05. SSH_AUTH_SOCK Points At Nothing](05-ssh-auth-sock-points-at-nothing.md)
> needs no other program, so run it on every machine.

## Purpose

This feature's tests check that `sshepherd status` finds the SSH agents other
than the Windows service, names each with an `also found:` line, names the
agent `ssh` will use with the `ssh uses:` line, and warns on standard error
when `ssh` uses an agent sshepherd doesn't manage. Each test runs with one
other program: Git for Windows' `ssh-agent`, PuTTY's Pageant, 1Password or
Bitwarden, or with `SSH_AUTH_SOCK` pointing at a pipe nobody serves.

The [other-agent detection definition](https://github.com/TonyMarkham/sshepherd/blob/main/PLAN.md#feature-other-agent-detection)
leaves some results open, and these tests check what the code does in those
places: it says `status` shows a conflict "with its fix", but the warning it
words names no fix; it says each agent is reported with whether it answers,
but no line shows that, and agents that don't answer are left out; and it
gives no wording for `ssh` pointing at an agent that isn't there.

## Shared Prerequisites

- [01. Report A Running Agent](../01-status/01-report-a-running-agent.md) has passed, so
  `status`'s output with no other agent is known.
- No other SSH agent running at the start, apart from the one the test itself
  starts.
- `SSH_AUTH_SOCK` not set in PowerShell, and no `IdentityAgent` line in
  `~/.ssh/config`, as [01. Report A Running Agent](../01-status/01-report-a-running-agent.md)
  checks.
- An ordinary console, one opened without **Run as administrator**. If the
  administrator console from
  [05. No Prompt When Already An Administrator](../13-elevation/05-no-prompt-when-already-admin.md)
  is still open, close it, and go back to your ordinary test console.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Git For Windows Agent In Use](01-git-for-windows-agent-in-use.md) | In Git Bash, where `SSH_AUTH_SOCK` names Git's agent, `status` says `ssh` uses it and warns. | All |
| [02. Git For Windows Agent Not In Use](02-git-for-windows-agent-not-in-use.md) | In PowerShell, Git's running agent is listed as also found, and `ssh` uses the Windows service. | All |
| [03. Find Pageant](03-find-pageant.md) | Pageant's pipe is listed as also found, while `ssh` uses the Windows service. | All |
| [04. Pageant In Use](04-pageant-in-use.md) | Once `IdentityAgent` points at Pageant, `status` says `ssh` uses it and warns. | All |
| [05. SSH_AUTH_SOCK Points At Nothing](05-ssh-auth-sock-points-at-nothing.md) | With `SSH_AUTH_SOCK` naming a pipe nobody serves, `status` names no agent for `ssh`. | All |
| [06. 1Password Or Bitwarden In Use](06-one-password-or-bitwarden-in-use.md) | With the Windows agent stopped and disabled, 1Password's or Bitwarden's agent on the Windows pipe is named, and `ssh` uses it. | All |

## Order

These tests are optional: run each one whose program you have, and skip the
rest. They are independent of one another, except that
[04. Pageant In Use](04-pageant-in-use.md) needs [03. Find Pageant](03-find-pageant.md) to
have passed.

### 1. Git For Windows Agent In Use

Run [01. Git For Windows Agent In Use](01-git-for-windows-agent-in-use.md) first if
you have Git for Windows, with Git Bash. It depends on no other test in this
feature.

### 2. Git For Windows Agent Not In Use

[02. Git For Windows Agent Not In Use](02-git-for-windows-agent-not-in-use.md) comes
next if you have Git for Windows, which it needs too. It depends on no other
test in this feature.

### 3. Find Pageant

Run [03. Find Pageant](03-find-pageant.md) if you have PuTTY 0.75 or later. It
depends on no other test in this feature, and comes before Pageant In Use,
which needs it to have passed.

### 4. Pageant In Use

[04. Pageant In Use](04-pageant-in-use.md) needs PuTTY 0.75 or later too, and needs
Find Pageant to have passed, so run it after Find Pageant.

### 5. SSH_AUTH_SOCK Points At Nothing

[05. SSH_AUTH_SOCK Points At Nothing](05-ssh-auth-sock-points-at-nothing.md) needs no
other program, so run it on every machine. It depends on no other test in this
feature.

### 6. 1Password Or Bitwarden In Use

Run [06. 1Password Or Bitwarden In Use](06-one-password-or-bitwarden-in-use.md) last,
if you have 1Password or Bitwarden. It depends on no other test in this
feature, but needs
[02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) and
[01. Disable A Running Agent](../04-enable-and-disable/01-disable-a-running-agent.md) to
have passed, because its Setup uses `stop` and `disable`.

## Next

Start with [01. Git For Windows Agent In Use](01-git-for-windows-agent-in-use.md).
