# 13. Elevation

> [!PURPOSE]
>
> This feature's tests check that `--elevate` runs one command with administrator rights without you opening an administrator console: that nothing elevates without it, that it asks through the UAC prompt, that the elevated command's output lands in your console, that declining the prompt is reported, that the elevated copy works with your own keys, and that it asks nothing when sshepherd already has administrator rights.
>
> The tests are run from an ordinary console, one started without **Run as administrator**, except [05. No Prompt When Already An Administrator](05-no-prompt-when-already-admin.md).

## Tests

| Test | What it checks | Platforms |
| --- | --- | --- |
| [01. Refuse Without Elevate](01-refuse-without-elevate.md) | A command that needs administrator rights refuses without `--elevate`, naming it. | All |
| [02. Output Appears In The Same Console](02-output-in-the-same-console.md) | An elevated command's output appears in the console it was run from. | All |
| [03. Decline The Administrator Prompt](03-decline-the-administrator-prompt.md) | Declining the UAC prompt is reported, and runs nothing. | All |
| [04. The Elevated Copy Sees Your Keys](04-elevated-copy-sees-your-keys.md) | The elevated command lists the same keys and key files as an ordinary one. | All |
| [05. No Prompt When Already An Administrator](05-no-prompt-when-already-admin.md) | In an administrator console, `--elevate` runs the command without a UAC prompt. | All |

> [!NEXT]
>
> [01. Refuse Without Elevate](01-refuse-without-elevate.md)
