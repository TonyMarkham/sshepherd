# 08. Add Keys

## Purpose

This feature's tests check that `sshepherd keys add` puts a key into the agent
with Windows' own `ssh-add`, whether the key is named by its private key file,
its `.pub` file or its fingerprint, or not named at all. They check that a key
the agent already holds is skipped without a passphrase prompt, that the key
goes to the agent sshepherd checked whatever `SSH_AUTH_SOCK` says, that each
refusal names what went wrong and what to do, and that the agent keeps an
added key across a restart.

## Shared Prerequisites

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
| [01. Add By Private Key File](01-add-by-private-key-file.md) | A key named by its private key file is added, and reported as `keys list` shows it. | All |
| [02. Add A Key Already Held](02-add-a-key-already-held.md) | A key the agent already holds is reported and skipped, with no passphrase asked for. | All |
| [03. Add By Fingerprint](03-add-by-fingerprint.md) | A key named by its fingerprint is found in the `.ssh` folder and added. | All |
| [04. Add By Public Key File](04-add-by-public-key-file.md) | A key named by its `.pub` file is added from the private key beside it. | All |
| [05. Add Ignores SSH_AUTH_SOCK](05-add-ignores-ssh-auth-sock.md) | The key goes to the Windows agent even when `SSH_AUTH_SOCK` points somewhere else. | All |
| [06. Add With A Wrong Passphrase](06-add-with-a-wrong-passphrase.md) | A wrong passphrase shows `ssh-add`'s message, then how to try again. | All |
| [07. Add A Missing Key File](07-add-a-missing-key-file.md) | A path with no private key file is refused, naming `keys list`. | All |
| [08. Add An Unknown Fingerprint](08-add-an-unknown-fingerprint.md) | A fingerprint no key file has is refused, saying to give the path instead. | All |
| [09. Add The Standard Key Files](09-add-the-standard-key-files.md) | With no key named, the standard key files that exist are added, skipping any the agent holds. | All |
| [10. Refuse When There Are No Standard Key Files](10-refuse-when-there-are-no-standard-key-files.md) | With no key named and no standard key files, `keys add` refuses, naming `keys generate`. | All |
| [11. Add A Damaged Key File](11-add-a-damaged-key-file.md) | A key whose `.pub` file is damaged is refused with an error that says what is wrong. Step 1 can't pass yet. | All |
| [12. Add Refuses Without A Terminal](12-add-refuses-without-a-terminal.md) | With no terminal to ask for a passphrase, `keys add` refuses at once. | All |
| [13. Keys Survive A Restart](13-keys-survive-a-restart.md) | A key added to the agent is still there after the agent stops and starts. | All |

## Order

Run the tests in the order of the table. Every test that needs a test key
makes its own, so none depends on another's key.

### 1. Add By Private Key File

Run [01. Add By Private Key File](01-add-by-private-key-file.md) first, because the
tests after it read its output format.

### 2. Add A Key Already Held

[02. Add A Key Already Held](02-add-a-key-already-held.md) comes next. It needs Add By
Private Key File to have passed.

### 3. Add By Fingerprint

[03. Add By Fingerprint](03-add-by-fingerprint.md) needs Add By Private Key File to
have passed.

### 4. Add By Public Key File

[04. Add By Public Key File](04-add-by-public-key-file.md) needs Add By Private Key
File to have passed.

### 5. Add Ignores SSH_AUTH_SOCK

[05. Add Ignores SSH_AUTH_SOCK](05-add-ignores-ssh-auth-sock.md) needs Add By Private
Key File to have passed.

### 6. Add With A Wrong Passphrase

[06. Add With A Wrong Passphrase](06-add-with-a-wrong-passphrase.md) needs Add By
Private Key File to have passed.

### 7. Add A Missing Key File

[07. Add A Missing Key File](07-add-a-missing-key-file.md) makes no key, and depends
on no other test.

### 8. Add An Unknown Fingerprint

[08. Add An Unknown Fingerprint](08-add-an-unknown-fingerprint.md) makes no key, and
depends on no other test.

### 9. Add The Standard Key Files

[09. Add The Standard Key Files](09-add-the-standard-key-files.md) uses your own
standard key files. It depends on Add By Private Key File and on Add A Key
Already Held, because it checks the same skip for your own standard keys, and
it is skipped when you have no standard key files.

### 10. Refuse When There Are No Standard Key Files

[10. Refuse When There Are No Standard Key Files](10-refuse-when-there-are-no-standard-key-files.md)
makes no key, and depends on no other test.

### 11. Add A Damaged Key File

[11. Add A Damaged Key File](11-add-a-damaged-key-file.md) makes a damaged pair that
is not a key, and depends on no other test.

### 12. Add Refuses Without A Terminal

[12. Add Refuses Without A Terminal](12-add-refuses-without-a-terminal.md) needs Add
By Private Key File to have passed.

### 13. Keys Survive A Restart

[13. Keys Survive A Restart](13-keys-survive-a-restart.md) comes last. It stops and
starts the agent, so it needs
[02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) and
[04. Start A Stopped Agent](../03-start-and-stop/04-start-a-stopped-agent.md) to have
passed, as well as Add By Private Key File.

## Next

Start with [01. Add By Private Key File](01-add-by-private-key-file.md).
