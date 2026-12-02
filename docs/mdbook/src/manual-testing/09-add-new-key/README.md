# 09. Add A New Key

> [!PURPOSE]
>
> This feature's tests check that `sshepherd keys add-new` makes a key exactly as `keys generate` does and then adds it exactly as `keys add` does, with the passphrase typed for each, that a key it could not add stays on disk with an error giving the command that adds it, and that with no terminal it refuses before making anything.
>
> The refusals for a stopped or disabled agent are checked later, in [01. Commands Refuse A Stopped Agent](../12-refusals/01-commands-refuse-a-stopped-agent.md) and [02. Commands Refuse A Disabled Agent](../12-refusals/02-commands-refuse-a-disabled-agent.md).

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Make And Add A Key](01-make-and-add-a-key.md) | A new key with a passphrase is made, then added to the agent. | All |
| [02. Keep A Key That Was Not Added](02-keep-a-key-that-was-not-added.md) | When adding fails, the new key stays on disk and the error gives the command that adds it. Step 2 can't pass yet. | All |
| [03. Add New Refuses Without A Terminal](03-add-new-refuses-without-a-terminal.md) | With no terminal, `keys add-new` refuses at once and makes nothing. | All |

> [!NEXT]
>
> [01. Make And Add A Key](01-make-and-add-a-key.md)
