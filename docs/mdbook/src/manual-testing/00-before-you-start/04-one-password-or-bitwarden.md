# 04. 1Password Or Bitwarden

> [!PURPOSE]
>
> [06. 1Password Or Bitwarden In Use](../14-other-agents/06-one-password-or-bitwarden-in-use.md) needs 1Password or Bitwarden, with its SSH agent.
>
> If you have neither, skip this page and that test.
>
> Step 2 applies to everyone who has either app, even if you skip that test: the app's SSH agent serves the same pipe as the Windows service.

### 1. Check you have 1Password or Bitwarden

> [!WHY]
>
> The 1Password or Bitwarden test is optional, and needs 1Password or Bitwarden, with its SSH agent.

> [!WARNING]
>
> If you have neither, skip the rest of this page, and later skip [06. 1Password Or Bitwarden In Use](../14-other-agents/06-one-password-or-bitwarden-in-use.md), which needs one: go on to [01. Status](../01-status/README.md).

> [!EXPECTED]
>
> You have 1Password or Bitwarden, with its SSH agent.

### 2. Check the app's SSH agent setting is off

> [!WHY]
>
> The app's SSH agent serves the Windows agent's pipe, so while it is on, the tests would not reach the Windows service; and the teardown of [06. 1Password Or Bitwarden In Use](../14-other-agents/06-one-password-or-bitwarden-in-use.md) turns the setting off, so it must be off now for that teardown to leave it as it was.

> [!NOTE]
>
> Look in the app's settings, by its own instructions.

> [!WARNING]
>
> If it is on, turn it off by the app's own instructions, then check again.

> [!EXPECTED]
>
> The app's SSH agent setting is off.

> [!NEXT]
>
> [01. Status](../01-status/README.md)
