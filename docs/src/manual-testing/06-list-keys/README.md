# 06. List Keys

## Purpose

These tests check that `sshepherd keys list` shows, in one table, the key files
in your `.ssh` folder and the keys the agent holds, matched by fingerprint,
with whether the agent holds each one and which file it comes from. They also
check that a damaged key file is reported after the table without stopping it,
and that an agent holding no keys gets a note. Last, they check that with the
agent stopped, or stopped and disabled, the key files are still listed, and
the not-running or disabled message follows them on standard error.

## Shared Prerequisites

- An ordinary console, not one opened with **Run as administrator**. If the
  administrator console from the Cleanup of
  [05. Autostart Refuses A Disabled Agent](../05-autostart/05-autostart-refuses-a-disabled-agent.md)
  is still open, close it, and run these tests in your ordinary test console.
- Your `.ssh` folder exists. Check it with this command:

  ```powershell shell-windows
  Test-Path "$HOME\.ssh"
  ```

  > [!EXPECTED]
  >
  > It prints `True`.

- The agent is running, which
  [01. Report A Running Agent](../01-status/01-report-a-running-agent.md) checks.
- `SSH_AUTH_SOCK` not set in this console, so Windows' `ssh-add`, which Setup
  and Cleanup run, talks to the Windows agent. Check it with this command:

  ```powershell shell-windows
  $env:SSH_AUTH_SOCK
  ```

  > [!EXPECTED]
  >
  > Nothing is printed.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. List Key Files And Agent Keys](01-list-key-files-and-agent-keys.md) | Key files and agent keys are matched by fingerprint, with `in agent`, `not in agent` and `(no matching key file)` rows. | All |
| [02. Skip A Damaged Key File](02-skip-a-damaged-key-file.md) | A `.pub` file that is not a public key is reported after the table, and the table still shows. | All |
| [03. Note An Agent With No Keys](03-note-an-agent-with-no-keys.md) | An agent holding no keys while key files exist gets a note on standard error. | All |
| [04. List Keys With A Stopped Agent](04-list-keys-with-a-stopped-agent.md) | With the agent stopped, the key files are still listed, and the stopped error naming `sshepherd start` follows on standard error. | All |
| [05. List Keys With A Disabled Agent](05-list-keys-with-a-disabled-agent.md) | With the agent stopped and disabled, the key files are still listed, and the disabled error naming `sshepherd enable --elevate` follows on standard error. | All |

## Order

Run the tests in the order of the table. Each one makes and deletes its own
test files.

### 1. List Key Files And Agent Keys

Run [01. List Key Files And Agent Keys](01-list-key-files-and-agent-keys.md) first,
because Note An Agent With No Keys needs it to have passed.

### 2. Skip A Damaged Key File

[02. Skip A Damaged Key File](02-skip-a-damaged-key-file.md) comes next. It depends
on no other test here.

### 3. Note An Agent With No Keys

[03. Note An Agent With No Keys](03-note-an-agent-with-no-keys.md) needs
List Key Files And Agent Keys to have passed: it reads the same table, and it
takes every key out of the agent, your own included, and adds them back in its
Cleanup.

### 4. List Keys With A Stopped Agent

[04. List Keys With A Stopped Agent](04-list-keys-with-a-stopped-agent.md) comes
near the end: its Setup stops the agent, so it needs
[02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) to have
passed.

### 5. List Keys With A Disabled Agent

[05. List Keys With A Disabled Agent](05-list-keys-with-a-disabled-agent.md) comes
last: its Setup stops, and disables, the agent, so it needs
[02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) and
[01. Disable A Running Agent](../04-enable-and-disable/01-disable-a-running-agent.md) to
have passed.

## Next

Start with [01. List Key Files And Agent Keys](01-list-key-files-and-agent-keys.md).
