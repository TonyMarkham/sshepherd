# 16. Config

> [!PURPOSE]
>
> This feature's tests check that `sshepherd config` keeps a block of its own at the top of `~/.ssh/config` that makes `ssh` find the agent: that it adds nothing when `ssh` already finds it, shows the block without writing it under `--dry-run`, adds it when `ssh` would look elsewhere, says when it is already up to date, updates a block that was changed by hand, leaving every other line alone, and keeps the access list of the file it replaces.
>
> Each test runs on a test file the setup puts in place of your `~/.ssh/config`, and the teardown puts yours back.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Nothing To Add When ssh Finds The Agent](01-nothing-to-add.md) | With nothing pointing `ssh` elsewhere, `config` says there is nothing to add and writes nothing. | All |
| [02. Dry Run Shows The Block](02-dry-run-shows-the-block.md) | With `SSH_AUTH_SOCK` pointing elsewhere, `config --dry-run` shows the block and writes nothing. | All |
| [03. Add The Block](03-add-the-block.md) | With `SSH_AUTH_SOCK` pointing elsewhere, `config` adds the block at the top, and `ssh` then finds the agent. | All |
| [04. Block Already Up To Date](04-block-already-up-to-date.md) | `config` on a file that holds its block says it is up to date and writes nothing. | All |
| [05. Update A Changed Block](05-update-a-changed-block.md) | `config` on a file whose block was changed by hand puts it right, in the same place. | All |
| [06. Keep The File's Access List](06-keep-the-file-access-list.md) | `config` adding its block to a file whose access list was narrowed keeps that list, and `ssh` still reads the file. | All |

> [!NEXT]
>
> [01. Nothing To Add When ssh Finds The Agent](01-nothing-to-add.md)
