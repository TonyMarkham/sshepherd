# sshepherd on Windows

sshepherd looks after the SSH agent that comes with Windows. An SSH agent holds your SSH keys once they're unlocked, so `ssh` and `git` can log you in to servers and sites such as GitHub without asking for your key's passphrase every time.

This guide takes you from nothing to a working key in the agent. You don't need to have used SSH before.

Run every command here in PowerShell. Where a command needs administrator rights, add `--elevate` and approve the Windows prompt that appears. sshepherd never asks for administrator rights without `--elevate`.

## 1. Install the OpenSSH Client

The agent, `ssh`, `ssh-add` and `ssh-keygen` all come with Windows' OpenSSH Client. Most Windows 10 and 11 machines already have it.

Check with:

```powershell
sshepherd status
```

If it ends with `next: add the OpenSSH Client optional feature in Settings, under System, then Optional features`, do exactly that, then run `sshepherd status` again.

## 2. Install sshepherd

sshepherd isn't published yet. Build it from this repository with [Rust](https://rustup.rs) installed:

```powershell
cargo install --path crates/cli
```

That puts `sshepherd.exe` in `%USERPROFILE%\.cargo\bin`, which the Rust installer adds to your `PATH`.

## 3. Get the agent running

Windows ships the agent disabled. Run each of these once:

```powershell
sshepherd enable --elevate
sshepherd start
```

`enable` lets the agent run. It prints ``enabled the SSH agent; `sshepherd start` starts it``, or `the SSH agent is already enabled`. `start` starts it, and prints `started the SSH agent at \\.\pipe\openssh-ssh-agent`, or `the SSH agent is already running at \\.\pipe\openssh-ssh-agent`.

Then set the machine up once, so you never need administrator rights for the agent again:

```powershell
sshepherd setup --dry-run
sshepherd setup --elevate
```

`setup` makes three changes:

- `enable the SSH agent`
- `start the SSH agent at boot`
- `let you stop the SSH agent without administrator rights`

It lists them first, each as `will change:` or `already in place:`. `--dry-run` stops after the list and asks for nothing. With `--elevate` it asks for administrator rights once, then prints a `changed:` line for each change it makes. Running it again changes nothing.

`sshepherd status` now shows `running (automatic) at \\.\pipe\openssh-ssh-agent`.

## 4. Make a key and add it to the agent

```powershell
sshepherd keys add-new
```

This makes a new Ed25519 key in `%USERPROFILE%\.ssh`, named `id_ed25519`, then adds it to the agent.

It asks for the passphrase three times: `ssh-keygen` asks for it, then asks you to type it again, while making the key, and `ssh-add` asks for it once more while adding it. The passphrase protects the key file. Choose one you'll remember: nobody can recover it.

It prints where the two files are:

- the line starting `private key, keep it secret:` names the private key. Never share it or copy it anywhere.
- the line starting `public key, give it to servers and sites such as GitHub:` names the `.pub` file. That's the one you paste into GitHub's SSH keys page, or put on a server.

`sshepherd keys list` shows your key files and which keys the agent holds. The Windows agent keeps its keys when it stops and when Windows restarts, until `sshepherd keys remove` removes them.

To add a key you already have, run `sshepherd keys add`, with the key file's path, or with no argument to add the usual `id_ed25519`, `id_ecdsa` and `id_rsa` files in `%USERPROFILE%\.ssh`.

## 5. Make ssh use the agent

Windows' own `ssh` finds the agent with no setup. Check with:

```powershell
sshepherd status
```

The line starting `ssh uses:` should name `the Windows ssh-agent service`.

If `ssh` is pointed somewhere else, `sshepherd start` says ``note: ssh won't find this agent yet; run `sshepherd config` ``. That happens when the `SSH_AUTH_SOCK` environment variable, or an `IdentityAgent` line in `%USERPROFILE%\.ssh\config`, names another agent. Then run:

```powershell
sshepherd config --dry-run
sshepherd config
```

`config` adds this block to the top of `%USERPROFILE%\.ssh\config`, and never changes the rest of the file:

```text
# sshepherd: start of managed block
IdentityAgent //./pipe/openssh-ssh-agent
# sshepherd: end of managed block
```

When `ssh` already finds the agent, it says `nothing to add: ssh already finds the SSH agent` and writes nothing.

For programs that read `SSH_AUTH_SOCK` rather than `~/.ssh/config`, fix the variable in the current PowerShell window with:

```powershell
sshepherd env | Invoke-Expression
```

When the variable doesn't need changing, `env` says `nothing to set: ssh finds the SSH agent without SSH_AUTH_SOCK`.

## Pitfalls

### Git Bash has its own ssh

Git for Windows comes with its own `ssh`, `ssh-add` and `ssh-agent`. They can't reach the Windows agent, so in Git Bash `ssh-add -l` can't list the keys the Windows agent holds. `sshepherd env` in Git Bash says `note: Git Bash's own ssh can't use the Windows SSH agent`.

Use the Windows programs by their full path instead, for example:

```bash
/c/Windows/System32/OpenSSH/ssh-add.exe -l
```

In PowerShell that's `C:\Windows\System32\OpenSSH\ssh-add.exe -l`.

### WSL can't reach the agent yet

Linux programs in WSL can't open the Windows agent's pipe. sshepherd will relay it once its bridge mode exists. Until then, WSL needs its own agent or a relay such as [npiperelay](https://github.com/jstarks/npiperelay).

### Another agent took the pipe

1Password and Bitwarden can serve SSH keys themselves, on the same pipe as the Windows agent, and need the Windows agent stopped to do it. `sshepherd status` lists every agent it finds, and warns, starting `warning: ssh uses`, when `ssh` is using one sshepherd doesn't manage.

### Locking isn't supported

The Windows agent can't be locked. `sshepherd keys lock` says `the SSH agent doesn't support locking`.

### sudo-env isn't needed

An elevated process on Windows uses the same agent, so `sshepherd sudo-env` only says `sudo-env isn't needed here: an elevated process uses the same SSH agent`.

## Every command

`sshepherd --help` lists them, and `sshepherd <command> --help` explains each.
