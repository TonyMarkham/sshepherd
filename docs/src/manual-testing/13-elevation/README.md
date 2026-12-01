# 13. Elevation

## Purpose

This feature's tests check that `--elevate` runs one command with
administrator rights without you opening an administrator console: that
nothing elevates without it, that it asks through the UAC prompt, that the
elevated command's output lands in your console, that declining the prompt is
reported, that the elevated copy works with your own keys, and that it asks
nothing when sshepherd already has administrator rights.

## Shared Prerequisites

- Your account is in the Administrators group, and you approve each UAC prompt
  yourself, as [Before You Start](../README.md#before-you-start) says.
- The tests are run from an ordinary console, one started without **Run as
  administrator**, except
  [05. No Prompt When Already An Administrator](05-no-prompt-when-already-admin.md).
  If the administrator console from the Cleanup of
  [02. Commands Refuse A Disabled Agent](../12-refusals/02-commands-refuse-a-disabled-agent.md)
  is still open, close it, and go back to your ordinary test console.

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Refuse Without Elevate](01-refuse-without-elevate.md) | A command that needs administrator rights refuses without `--elevate`, naming it. | All |
| [02. Output Appears In The Same Console](02-output-in-the-same-console.md) | An elevated command's output appears in the console it was run from. | All |
| [03. Decline The Administrator Prompt](03-decline-the-administrator-prompt.md) | Declining the UAC prompt is reported, and runs nothing. | All |
| [04. The Elevated Copy Sees Your Keys](04-elevated-copy-sees-your-keys.md) | The elevated command lists the same keys and key files as an ordinary one. | All |
| [05. No Prompt When Already An Administrator](05-no-prompt-when-already-admin.md) | In an administrator console, `--elevate` runs the command without a UAC prompt. | All |

## Order

One of these tests also uses `keys list`, which is why Elevation comes after
the key features.

### 1. Refuse Without Elevate

Run [01. Refuse Without Elevate](01-refuse-without-elevate.md) first. It comes before
[03. Decline The Administrator Prompt](03-decline-the-administrator-prompt.md), which
relies on `stop` being refused without administrator rights. It needs
[01. Report A Running Agent](../01-status/01-report-a-running-agent.md) to have passed.

### 2. Output Appears In The Same Console

[02. Output Appears In The Same Console](02-output-in-the-same-console.md) comes next.
It comes before [04. The Elevated Copy Sees Your Keys](04-elevated-copy-sees-your-keys.md)
and [05. No Prompt When Already An Administrator](05-no-prompt-when-already-admin.md),
which both read an elevated command's output in the console. It needs
[01. Report A Running Agent](../01-status/01-report-a-running-agent.md) to have passed.

### 3. Decline The Administrator Prompt

[03. Decline The Administrator Prompt](03-decline-the-administrator-prompt.md) comes
next. It relies on `stop` being refused without administrator rights, so it
needs [01. Refuse Without Elevate](01-refuse-without-elevate.md) to have passed.

### 4. The Elevated Copy Sees Your Keys

[04. The Elevated Copy Sees Your Keys](04-elevated-copy-sees-your-keys.md) comes
next. It reads an elevated command's output in the console, so it needs
[02. Output Appears In The Same Console](02-output-in-the-same-console.md) to have
passed. It also compares `keys list` output, checked in
[01. List Key Files And Agent Keys](../06-list-keys/01-list-key-files-and-agent-keys.md).

### 5. No Prompt When Already An Administrator

[05. No Prompt When Already An Administrator](05-no-prompt-when-already-admin.md)
comes last. It reads an elevated command's output in the console, so it needs
[02. Output Appears In The Same Console](02-output-in-the-same-console.md) to have
passed.

## Next

Start with [01. Refuse Without Elevate](01-refuse-without-elevate.md).
