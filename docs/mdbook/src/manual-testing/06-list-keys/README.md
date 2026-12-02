# 06. List Keys

> [!PURPOSE]
>
> This feature's tests check that `sshepherd keys list` shows, in one table, the key files in your `.ssh` folder and the keys the agent holds, matched by fingerprint, that it reports a damaged key file and an agent holding no keys after the table, and that with the agent stopped, or stopped and disabled, it still lists the key files and gives the not-running or disabled error after them.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. List Key Files And Agent Keys](01-list-key-files-and-agent-keys.md) | Key files and agent keys are matched by fingerprint, with `in agent`, `not in agent` and `(no matching key file)` rows. | All |
| [02. Skip A Damaged Key File](02-skip-a-damaged-key-file.md) | A `.pub` file that is not a public key is reported after the table, and the table still shows. | All |
| [03. Note An Agent With No Keys](03-note-an-agent-with-no-keys.md) | An agent holding no keys while key files exist gets a note on standard error. | All |
| [04. List Keys With A Stopped Agent](04-list-keys-with-a-stopped-agent.md) | With the agent stopped, the key files are still listed, and the stopped error naming `sshepherd start` follows on standard error. | All |
| [05. List Keys With A Disabled Agent](05-list-keys-with-a-disabled-agent.md) | With the agent stopped and disabled, the key files are still listed, and the disabled error naming `sshepherd enable --elevate` follows on standard error. | All |

> [!NEXT]
>
> [01. List Key Files And Agent Keys](01-list-key-files-and-agent-keys.md)
