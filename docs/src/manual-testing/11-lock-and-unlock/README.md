# 11. Lock And Unlock

## Purpose

This feature's tests check `sshepherd keys lock` and `sshepherd keys unlock`
on the Windows agent, which cannot be locked: it hangs up when asked. Both
commands ask for their passphrase without showing it, `lock` twice and
`unlock` once, then say plainly that the agent doesn't support locking. `lock`
refuses an empty passphrase, or two that differ, before sending anything. Both
refuse at once when there is no terminal to ask at.

## Shared Prerequisites

- `SSH_AUTH_SOCK` not set in the console, so Windows' own `ssh-add` talks to
  the Windows agent, the one sshepherd always talks to.
- No `IdentityAgent` line in `~/.ssh/config`, so `ssh` uses the Windows agent
  too, as the `sshepherd status` check in
  [01. Lock Is Unsupported](01-lock-is-unsupported.md) expects.
- The agent is running and enabled, as
  [Before You Start](../README.md#before-you-start) sets it up. Locking a
  stopped or disabled agent is checked in
  [01. Commands Refuse A Stopped Agent](../12-refusals/01-commands-refuse-a-stopped-agent.md)
  and
  [02. Commands Refuse A Disabled Agent](../12-refusals/02-commands-refuse-a-disabled-agent.md).
- An ordinary console. No elevated rights are needed.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Lock Is Unsupported](01-lock-is-unsupported.md) | `keys lock` asks twice, then says the agent doesn't support locking, and the agent keeps working. Step 2 can't pass yet. | All |
| [02. Lock Refuses An Empty Passphrase](02-lock-refuses-an-empty-passphrase.md) | An empty passphrase is refused, and the agent is not locked. Step 2 can't pass yet. | All |
| [03. Lock Refuses Differing Passphrases](03-lock-refuses-differing-passphrases.md) | Two passphrases that differ are refused, and the agent is not locked. Step 2 can't pass yet. | All |
| [04. Unlock Is Unsupported](04-unlock-is-unsupported.md) | `keys unlock` asks once, then says the agent doesn't support locking. Step 2 can't pass yet. | All |
| [05. Lock And Unlock Refuse Without A Terminal](05-lock-and-unlock-refuse-without-a-terminal.md) | With no terminal, both refuse at once without asking. | All |

## Order

### 1. Lock Is Unsupported

Run [01. Lock Is Unsupported](01-lock-is-unsupported.md) first: it shows the agent
cannot be locked, which every later test assumes.

### 2. Lock Refuses An Empty Passphrase

[02. Lock Refuses An Empty Passphrase](02-lock-refuses-an-empty-passphrase.md) comes
next. It depends on no test before it.

### 3. Lock Refuses Differing Passphrases

[03. Lock Refuses Differing Passphrases](03-lock-refuses-differing-passphrases.md)
comes next. It depends on no test before it.

### 4. Unlock Is Unsupported

[04. Unlock Is Unsupported](04-unlock-is-unsupported.md) comes after
[01. Lock Is Unsupported](01-lock-is-unsupported.md), and needs it to have passed,
apart from its step 2, which can't pass yet, so the agent is known not to be
locked when `unlock` is asked.

### 5. Lock And Unlock Refuse Without A Terminal

[05. Lock And Unlock Refuse Without A Terminal](05-lock-and-unlock-refuse-without-a-terminal.md)
comes last. It depends on no test before it.

## Next

Start with [01. Lock Is Unsupported](01-lock-is-unsupported.md).
