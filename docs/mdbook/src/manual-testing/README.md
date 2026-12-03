# Manual Testing

> [!PURPOSE]
>
> These tests check `sshepherd`'s commands by hand on a real Windows machine, because each one changes the machine.

## Platforms

Windows.

## Features

| Feature | What its tests cover | Platforms |
| --- | --- | --- |
| [00. Before You Start](00-before-you-start/README.md) | What every test needs, the build, and each SSH agent the tests use. | All |
| [01. Status](01-status/README.md) | Reporting a running agent's state, startup type and pipe, and the agent `ssh` uses. | All |
| [02. Command Line](02-command-line/README.md) | Help, version, and the message for a wrong argument. | All |
| [03. Start And Stop](03-start-and-stop/README.md) | Starting and stopping the agent, and saying so when there is nothing to do. | All |
| [04. Enable And Disable](04-enable-and-disable/README.md) | Letting the agent start or stopping it from starting, and the disabled report. | All |
| [05. Autostart](05-autostart/README.md) | Choosing whether the agent starts by itself at boot. | All |
| [06. List Keys](06-list-keys/README.md) | Listing key files and the keys the agent holds with `keys list`. | All |
| [07. Generate Keys](07-generate-keys/README.md) | Making new key pairs with `keys generate`, and the names it refuses. | All |
| [08. Add Keys](08-add-keys/README.md) | Adding keys to the agent with `keys add`, and keeping them across a restart. | All |
| [09. Add A New Key](09-add-new-key/README.md) | Making a key and adding it in one step with `keys add-new`. | All |
| [10. Remove Keys](10-remove-keys/README.md) | Taking keys out of the agent with `keys remove`. | All |
| [11. Lock And Unlock](11-lock-and-unlock/README.md) | Locking and unlocking the agent, which the Windows agent does not support. | All |
| [12. Refusals](12-refusals/README.md) | Every command that needs a usable agent refusing a stopped or disabled one before doing anything. | All |
| [13. Elevation](13-elevation/README.md) | Running one command with administrator rights through `--elevate`. | All |
| [14. Other Agents](14-other-agents/README.md) | Finding other SSH agents, and warning when `ssh` uses one of them. | All |
| [15. Setup](15-setup/README.md) | Setting the machine up once so that day-to-day commands need no administrator rights. | All |
| [16. Config](16-config/README.md) | Keeping sshepherd's block in `~/.ssh/config` so that `ssh` finds the agent. | All |
| [17. Env](17-env/README.md) | Printing shell code that points `SSH_AUTH_SOCK` at the agent when it points elsewhere. | All |
| [18. Sudo-Env](18-sudo-env/README.md) | Saying `sudo-env` isn't needed on Windows. | All |

> [!NEXT]
>
> [00. Before You Start](00-before-you-start/README.md)
