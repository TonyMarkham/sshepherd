# 15. Setup

> [!PURPOSE]
>
> This feature's tests check that `sshepherd setup` lists the changes it makes so day-to-day commands need no administrator rights, makes nothing without `--elevate`, makes each change with one UAC prompt, lets you stop and start the agent without administrator rights afterwards, and asks nothing when every change is already in place.
>
> The tests are run from an ordinary console, one started without **Run as administrator**.
>
> Each test's setup doc records the agent's startup type and who may control it, and its teardown doc puts both back.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Dry Run Lists The Changes](01-dry-run-lists-the-changes.md) | `setup --dry-run` lists all three changes and changes nothing. | All |
| [02. Refuse Without Elevate](02-refuse-without-elevate.md) | `setup` without `--elevate` lists the changes, then refuses, naming `--elevate`. | All |
| [03. Make Each Change](03-make-each-change.md) | `setup --elevate` makes each change and says so in the same console. | All |
| [04. Stop And Start Without Elevate](04-stop-and-start-without-elevate.md) | After `setup`, `stop` and `start` work without administrator rights. | All |
| [05. Setup Again Changes Nothing](05-setup-again-changes-nothing.md) | `setup --elevate` when every change is in place says so, and shows no UAC prompt. | All |

> [!NEXT]
>
> [01. Dry Run Lists The Changes](01-dry-run-lists-the-changes.md)
