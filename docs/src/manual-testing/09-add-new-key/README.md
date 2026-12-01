# 09. Add A New Key

## Purpose

This feature's tests check that `sshepherd keys add-new` makes a key exactly
as `keys generate` does and then adds it exactly as `keys add` does, with the
passphrase typed for each, that a key it could not add stays on disk with an
error giving the command that adds it, and that with no terminal it refuses
before making anything.

## Shared Prerequisites

- [01. Generate A Key In The .ssh Folder](../07-generate-keys/01-generate-a-key-in-the-ssh-folder.md)
  and [01. Add By Private Key File](../08-add-keys/01-add-by-private-key-file.md) have
  passed: `keys add-new` prints their messages.
- Your `.ssh` folder exists. Check with:

  ```powershell shell-windows
  Test-Path "$HOME\.ssh"
  ```

  > [!EXPECTED]
  >
  > It prints `True`.

- The agent is running and enabled. Check with:

  ```powershell shell-windows
  sshepherd status
  ```

  > [!EXPECTED]
  >
  > Its first line starts with `running (automatic)`.

- `SSH_AUTH_SOCK` is not set in the console you run the tests in. Check with:

  ```powershell shell-windows
  $env:SSH_AUTH_SOCK
  ```

  > [!EXPECTED]
  >
  > Nothing is printed.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Make And Add A Key](01-make-and-add-a-key.md) | A new key with a passphrase is made, then added to the agent. | All |
| [02. Keep A Key That Was Not Added](02-keep-a-key-that-was-not-added.md) | When adding fails, the new key stays on disk and the error gives the command that adds it. Step 2 can't pass yet. | All |
| [03. Add New Refuses Without A Terminal](03-add-new-refuses-without-a-terminal.md) | With no terminal, `keys add-new` refuses at once and makes nothing. | All |

## Order

Run the tests in the order of the table. Each uses its own test key name, so
none depends on another's key. The refusals for a stopped or disabled agent are
checked later, in
[01. Commands Refuse A Stopped Agent](../12-refusals/01-commands-refuse-a-stopped-agent.md)
and [02. Commands Refuse A Disabled Agent](../12-refusals/02-commands-refuse-a-disabled-agent.md).

### 1. Make And Add A Key

Run [01. Make And Add A Key](01-make-and-add-a-key.md) first. It depends on no other
test here.

### 2. Keep A Key That Was Not Added

[02. Keep A Key That Was Not Added](02-keep-a-key-that-was-not-added.md) comes next.
It depends on
[06. Add With A Wrong Passphrase](../08-add-keys/06-add-with-a-wrong-passphrase.md),
because its error contains that test's `ssh-add` error.

### 3. Add New Refuses Without A Terminal

[03. Add New Refuses Without A Terminal](03-add-new-refuses-without-a-terminal.md)
comes last. It depends on no other test here.

## Next

Start with [01. Make And Add A Key](01-make-and-add-a-key.md).
