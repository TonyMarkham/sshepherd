# 10. Remove Keys

## Purpose

This feature's tests check that `sshepherd keys remove` takes keys out of the
agent and leaves the key files alone. One key is named by its fingerprint or
one of its files. Removing every key always needs `--all`. On Windows the
output says the removal is permanent, because the agent keeps its keys across
restarts. A key the agent does not hold, a damaged key file, leaving out the
key without `--all`, and a key given together with `--all` are each refused.

## Shared Prerequisites

- `SSH_AUTH_SOCK` not set in the console, so Windows' own `ssh-add` talks to
  the Windows agent, the one sshepherd always talks to.
- [01. Add By Private Key File](../08-add-keys/01-add-by-private-key-file.md) has passed,
  so the test keys' `keys list` rows are known to be right.
- Your `.ssh` folder, `$HOME\.ssh`, exists.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Remove By Fingerprint](01-remove-by-fingerprint.md) | A key named by its fingerprint is removed, and the output says it won't come back. | All |
| [02. Remove A Key Not Held](02-remove-a-key-not-held.md) | A key the agent does not hold is refused with an error naming `keys list`. | All |
| [03. Remove By Key File](03-remove-by-key-file.md) | A key named by its private key file or its `.pub` is removed, and both files stay. | All |
| [04. Remove A Damaged Key File](04-remove-a-damaged-key-file.md) | A `.pub` file that is not a public key is refused with the definition's error. Step 1 can't pass yet. | All |
| [05. Remove Needs A Key Or All](05-remove-needs-a-key-or-all.md) | Leaving out the key, without `--all`, is an argument error and removes nothing. | All |
| [06. Remove Refuses A Key With All](06-remove-refuses-a-key-with-all.md) | A key given together with `--all` is an argument error and removes nothing. | All |
| [07. A Removal Survives A Restart](07-removal-survives-a-restart.md) | A removed key stays out of the agent after it stops and starts again. | All |
| [08. Remove Every Key](08-remove-every-key.md) | `--all` empties the agent, and says the removal is permanent. | All |
| [09. Remove Every Key From An Empty Agent](09-remove-every-key-from-an-empty-agent.md) | `--all` on an empty agent says the same. | All |

## Order

Each test that needs a key makes its own, so none depends on another's keys.

### 1. Remove By Fingerprint

Run [01. Remove By Fingerprint](01-remove-by-fingerprint.md) first. It needs no other
test in this feature.

### 2. Remove A Key Not Held

[02. Remove A Key Not Held](02-remove-a-key-not-held.md) comes next. It needs no other
test in this feature.

### 3. Remove By Key File

[03. Remove By Key File](03-remove-by-key-file.md) comes next. It needs no other test
in this feature, and must pass before
[07. A Removal Survives A Restart](07-removal-survives-a-restart.md), which uses its
command.

### 4. Remove A Damaged Key File

[04. Remove A Damaged Key File](04-remove-a-damaged-key-file.md) comes next. It needs
no other test in this feature.

### 5. Remove Needs A Key Or All

[05. Remove Needs A Key Or All](05-remove-needs-a-key-or-all.md) comes next. It needs
no other test in this feature.

### 6. Remove Refuses A Key With All

[06. Remove Refuses A Key With All](06-remove-refuses-a-key-with-all.md) comes next.
It needs no other test in this feature.

### 7. A Removal Survives A Restart

[07. A Removal Survives A Restart](07-removal-survives-a-restart.md) comes next. It
needs [03. Remove By Key File](03-remove-by-key-file.md), whose command it uses, and
[02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) and
[04. Start A Stopped Agent](../03-start-and-stop/04-start-a-stopped-agent.md) to have
passed.

### 8. Remove Every Key

Run [08. Remove Every Key](08-remove-every-key.md) and the test after it last: they
take your own keys out of the agent, and their Cleanup asks you to type each
key's passphrase to add it back. It must pass before
[09. Remove Every Key From An Empty Agent](09-remove-every-key-from-an-empty-agent.md).

### 9. Remove Every Key From An Empty Agent

[09. Remove Every Key From An Empty Agent](09-remove-every-key-from-an-empty-agent.md)
comes last. It needs [08. Remove Every Key](08-remove-every-key.md), and like it takes
your own keys out of the agent, so its Cleanup asks you to type each key's
passphrase to add it back.

## Next

Start with [01. Remove By Fingerprint](01-remove-by-fingerprint.md).
