# 01. Help Lists The Commands

## Purpose

This test checks that `sshepherd --help` lists the top-level commands and
`sshepherd keys --help` the `keys` commands, each with a description, and that
each of the two help pages lists its own options, on standard output. The
arguments and options of each single command, such as `keys remove --all`, are
not checked here. It passes when every command and option below is listed with
its description, and the help still shows with standard error hidden.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- An ordinary console. No elevated rights are needed.

## Setup

This test only reads help text, so there is nothing to record.

## Procedure

### 1. Show the help

```powershell shell-windows
sshepherd --help
```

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

```powershell shell-windows
sshepherd --help 2>$null
```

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

## Cleanup

### C1. Nothing to restore

Setup recorded nothing, so there is nothing to restore.

### C2. Next

Go on to [02. Show The Version](02-show-the-version.md).
