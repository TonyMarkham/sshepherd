# 08. Add Keys

> [!PURPOSE]
>
> This feature's tests check that `sshepherd keys add` puts a key into the agent with Windows' own `ssh-add`, whether the key is named by its private key file, its `.pub` file or its fingerprint, or not named at all, that a key the agent already holds is skipped without a passphrase prompt, that the key goes to the agent sshepherd checked whatever `SSH_AUTH_SOCK` says, that each refusal names what went wrong and what to do, and that the agent keeps an added key across a restart.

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

> [!NEXT]
>
> [01. Add By Private Key File](01-add-by-private-key-file.md)
