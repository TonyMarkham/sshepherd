# 07. Generate Keys

## Purpose

These tests check that `sshepherd keys generate` makes a new key pair with
Windows' own `ssh-keygen`, in the place its name says, of the type asked for,
and with the comment given, an empty comment, or `ssh-keygen`'s default
comment, and then says which file to keep secret, which to give to servers,
and how to add the key. They also check that it never needs the agent, never
adds the key to it, never writes over a file, and refuses a `.pub` name and a
console with no terminal before anything is made.

## Shared Prerequisites

- An ordinary console, not one opened with **Run as administrator**. If the
  administrator console from the Cleanup of
  [05. List Keys With A Disabled Agent](../06-list-keys/05-list-keys-with-a-disabled-agent.md)
  is still open, close it, and run these tests in your ordinary test console.
- Your `.ssh` folder exists. Making a missing `.ssh` folder is not tested here.
  Check it with this command:

  ```powershell shell-windows
  Test-Path "$HOME\.ssh"
  ```

  > [!EXPECTED]
  >
  > It prints `True`.

- These tests run in a console you type into, because `ssh-keygen` asks for
  the new key's passphrase there.
- `SSH_AUTH_SOCK` not set in this console, so Windows' `ssh-add`, which
  Cleanup runs, talks to the Windows agent. Check it with this command:

  ```powershell shell-windows
  $env:SSH_AUTH_SOCK
  ```

  > [!EXPECTED]
  >
  > Nothing is printed.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Generate A Key In The .ssh Folder](01-generate-a-key-in-the-ssh-folder.md) | A plain name makes an Ed25519 key in `.ssh`, with the comment given, and it is not added to the agent. | All |
| [02. Generate A Key With A Passphrase](02-generate-a-key-with-a-passphrase.md) | The passphrase typed at `ssh-keygen`'s prompts protects the new private key. | All |
| [03. Generate An ECDSA Key](03-generate-an-ecdsa-key.md) | `--type ecdsa` makes an ECDSA key, shown as `ecdsa-sha2-nistp256`. | All |
| [04. Generate A Key With An Empty Comment](04-generate-a-key-with-an-empty-comment.md) | An empty `--comment` makes a key with no comment, shown with one space before the type. | All |
| [05. Generate A Key With The Default Comment](05-generate-a-key-with-the-default-comment.md) | With no `--comment`, the key gets `ssh-keygen`'s default comment, your user and computer name. | All |
| [06. Generate An RSA Key At A Full Path](06-generate-an-rsa-key-at-a-full-path.md) | A full path is used as given, and the files go there rather than in `.ssh`. | All |
| [07. Generate Without A Running Agent](07-generate-without-a-running-agent.md) | A key is made while the agent is stopped, and the agent stays stopped. | All |
| [08. Refuse An Existing Key File](08-refuse-an-existing-key-file.md) | A name whose files already exist is refused before `ssh-keygen` runs, and the files are unchanged. | All |
| [09. Refuse A Public Key Name](09-refuse-a-public-key-name.md) | A name ending in `.pub` is refused, and nothing is made. | All |
| [10. Generate Refuses Without A Terminal](10-generate-refuses-without-a-terminal.md) | With no terminal to ask at, the command refuses at once, and nothing is made. | All |

## Order

Run the tests in the order of the table. Each one makes and deletes its own
test files.

### 1. Generate A Key In The .ssh Folder

Run [01. Generate A Key In The .ssh Folder](01-generate-a-key-in-the-ssh-folder.md)
first: it shows the full output, and the six tests after it need it to have
passed.

### 2. Generate A Key With A Passphrase

[02. Generate A Key With A Passphrase](02-generate-a-key-with-a-passphrase.md) comes
next. It needs Generate A Key In The .ssh Folder to have passed.

### 3. Generate An ECDSA Key

[03. Generate An ECDSA Key](03-generate-an-ecdsa-key.md) comes next. It needs
Generate A Key In The .ssh Folder to have passed.

### 4. Generate A Key With An Empty Comment

[04. Generate A Key With An Empty Comment](04-generate-a-key-with-an-empty-comment.md)
comes next. It needs Generate A Key In The .ssh Folder to have passed.

### 5. Generate A Key With The Default Comment

[05. Generate A Key With The Default Comment](05-generate-a-key-with-the-default-comment.md)
comes next. It needs Generate A Key In The .ssh Folder to have passed.

### 6. Generate An RSA Key At A Full Path

[06. Generate An RSA Key At A Full Path](06-generate-an-rsa-key-at-a-full-path.md)
comes next. It needs Generate A Key In The .ssh Folder to have passed.

### 7. Generate Without A Running Agent

[07. Generate Without A Running Agent](07-generate-without-a-running-agent.md) comes
next. It needs Generate A Key In The .ssh Folder to have passed, and also
[02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md), because its
Setup stops the agent. Run its Cleanup before going on.

### 8. Refuse An Existing Key File

[08. Refuse An Existing Key File](08-refuse-an-existing-key-file.md) comes next. It
depends on no other test.

### 9. Refuse A Public Key Name

[09. Refuse A Public Key Name](09-refuse-a-public-key-name.md) comes next. It depends
on no other test.

### 10. Generate Refuses Without A Terminal

[10. Generate Refuses Without A Terminal](10-generate-refuses-without-a-terminal.md)
comes last. It depends on no other test.

## Next

Start with [01. Generate A Key In The .ssh Folder](01-generate-a-key-in-the-ssh-folder.md).
