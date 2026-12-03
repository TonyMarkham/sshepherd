# 01. Help Lists The Commands

> [!PURPOSE]
>
> sshepherd's help lists its commands, each with a description, and the options of its level, on standard output: the top-level commands for `sshepherd --help`, and the `keys` commands for `sshepherd keys --help`.

> [!SETUP]
>
> [S01. Alias](../common/setup/S01-alias.md)

### 1. Show the help

> [!WHY]
>
> This checks that `--help` lists every top-level command and option with its description.

```powershell shell-windows
sshepherd --help
```

> [!WARNING]
>
> This output was captured before `setup`, `config`, `env` and `sudo-env` were added.
>
> Your output also has a line for each of those four commands, in that order, between the `keys` line and the `help` line, and every other line matches the block below.

```text expected-result
Detect, start, stop and configure the SSH agent on Windows, Linux and macOS

Usage: sshepherd.exe [OPTIONS] <COMMAND>

Commands:
  status     Show whether the native SSH agent is installed and running, and its startup type: disabled, manual or automatic
  start      Start the native SSH agent and show where clients can reach it. The agent must be enabled
  stop       Stop the native SSH agent
  enable     Let the native SSH agent start when asked. Does not start it, and keeps autostart as it is
  disable    Stop the native SSH agent from starting at all. An agent that is running keeps running until it is stopped
  autostart  Turn starting the native SSH agent at login or boot on or off. The agent must be enabled
  keys       Work with SSH keys: the key files in your .ssh folder, and the keys the SSH agent holds
  help       Print this message or the help of the given subcommand(s)

Options:
      --elevate  Ask for administrator rights, with a UAC prompt, and run the command with them. Does nothing when sshepherd already has them
  -h, --help     Print help
  -V, --version  Print version
```

### 2. Check the help is on standard output

> [!WHY]
>
> This checks that the help is written to standard output, not standard error.

```powershell shell-windows
sshepherd --help 2>$null
```

> [!WARNING]
>
> This output was captured before `setup`, `config`, `env` and `sudo-env` were added.
>
> Your output also has a line for each of those four commands, in that order, between the `keys` line and the `help` line, and every other line matches the block below.

```text expected-result
Detect, start, stop and configure the SSH agent on Windows, Linux and macOS

Usage: sshepherd.exe [OPTIONS] <COMMAND>

Commands:
  status     Show whether the native SSH agent is installed and running, and its startup type: disabled, manual or automatic
  start      Start the native SSH agent and show where clients can reach it. The agent must be enabled
  stop       Stop the native SSH agent
  enable     Let the native SSH agent start when asked. Does not start it, and keeps autostart as it is
  disable    Stop the native SSH agent from starting at all. An agent that is running keeps running until it is stopped
  autostart  Turn starting the native SSH agent at login or boot on or off. The agent must be enabled
  keys       Work with SSH keys: the key files in your .ssh folder, and the keys the SSH agent holds
  help       Print this message or the help of the given subcommand(s)

Options:
      --elevate  Ask for administrator rights, with a UAC prompt, and run the command with them. Does nothing when sshepherd already has them
  -h, --help     Print help
  -V, --version  Print version
```

### 3. Show the keys help

> [!WHY]
>
> This checks that `keys --help` lists every `keys` command and option with its description.

```powershell shell-windows
sshepherd keys --help
```

```text expected-result
Work with SSH keys: the key files in your .ssh folder, and the keys the SSH agent holds

Usage: sshepherd.exe keys [OPTIONS] <COMMAND>

Commands:
  list      List the key files in your .ssh folder and the keys the SSH agent holds, marking which keys are in the agent
  add       Add a key to the SSH agent with your system's ssh-add, which asks for the key's passphrase if it has one. On Windows, the agent keeps the key, even across restarts, until `keys remove` removes it
  remove    Remove a key from the SSH agent. Its key files are left alone
  lock      Lock the SSH agent with a passphrase you choose. It keeps its keys, but lists none and signs nothing until `keys unlock` is given the same passphrase
  unlock    Unlock the SSH agent with the passphrase it was locked with
  generate  Make a new key pair with your system's ssh-keygen, which asks for a passphrase to protect the private key. No file is ever written over. The key is not added to the SSH agent; `keys add-new` makes one and adds it
  add-new   Make a new key pair, as `keys generate` does, then add it to the SSH agent, as `keys add` does. The agent must be running before anything is made. ssh-keygen asks for the new key's passphrase, then ssh-add asks for it again to add the key, because sshepherd never holds the passphrase itself
  help      Print this message or the help of the given subcommand(s)

Options:
      --elevate  Ask for administrator rights, with a UAC prompt, and run the command with them. Does nothing when sshepherd already has them
  -h, --help     Print help
```

### 4. Check the keys help is on standard output

> [!WHY]
>
> This checks that the `keys` help is written to standard output, not standard error.

```powershell shell-windows
sshepherd keys --help 2>$null
```

```text expected-result
Work with SSH keys: the key files in your .ssh folder, and the keys the SSH agent holds

Usage: sshepherd.exe keys [OPTIONS] <COMMAND>

Commands:
  list      List the key files in your .ssh folder and the keys the SSH agent holds, marking which keys are in the agent
  add       Add a key to the SSH agent with your system's ssh-add, which asks for the key's passphrase if it has one. On Windows, the agent keeps the key, even across restarts, until `keys remove` removes it
  remove    Remove a key from the SSH agent. Its key files are left alone
  lock      Lock the SSH agent with a passphrase you choose. It keeps its keys, but lists none and signs nothing until `keys unlock` is given the same passphrase
  unlock    Unlock the SSH agent with the passphrase it was locked with
  generate  Make a new key pair with your system's ssh-keygen, which asks for a passphrase to protect the private key. No file is ever written over. The key is not added to the SSH agent; `keys add-new` makes one and adds it
  add-new   Make a new key pair, as `keys generate` does, then add it to the SSH agent, as `keys add` does. The agent must be running before anything is made. ssh-keygen asks for the new key's passphrase, then ssh-add asks for it again to add the key, because sshepherd never holds the passphrase itself
  help      Print this message or the help of the given subcommand(s)

Options:
      --elevate  Ask for administrator rights, with a UAC prompt, and run the command with them. Does nothing when sshepherd already has them
  -h, --help     Print help
```

> [!TEARDOWN]
>
> No teardown is needed.

> [!NEXT]
>
> [02. Show The Version](02-show-the-version.md)
