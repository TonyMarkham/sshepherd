# 02. Command Line

> [!PURPOSE]
>
> This feature's tests check what sshepherd does with its command line before any command runs: that `--help` lists the commands and the `keys` commands, that `--version` names the version, and that a wrong argument gets clap's usage message on standard error.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Help Lists The Commands](01-help-lists-the-commands.md) | `--help` lists the top-level commands and `keys --help` the `keys` commands, each with its own options, on standard output. | All |
| [02. Show The Version](02-show-the-version.md) | `--version` prints the name and version. | All |
| [03. An Unknown Command Is Named](03-unknown-command-is-named.md) | An unknown command gets clap's message naming it, on standard error. | All |
| [04. A Missing Argument Is Named](04-missing-argument-is-named.md) | A command missing its argument gets clap's message naming it. | All |

> [!NEXT]
>
> [01. Help Lists The Commands](01-help-lists-the-commands.md)
