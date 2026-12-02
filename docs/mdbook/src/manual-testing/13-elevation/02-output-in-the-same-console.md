# 02. Output Appears In The Same Console

> [!PURPOSE]
>
> A command run with `--elevate` from an ordinary console asks for administrator rights through the UAC prompt, then shows the elevated command's output in the console it was run from, not in a new window.

> [!SETUP]
>
> [Ordinary Console And Sole Agent](../common/setup/ordinary-console-and-sole-agent.md)

### 1. Run status with elevate

> [!WHY]
>
> `status` changes nothing, so it shows where the elevated command's output goes.

> [!WARNING]
>
> If you decline the UAC prompt, sshepherd prints `the administrator prompt was declined` instead of the status lines: run this step again, and approve the prompt.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt, so approve it.
>
> ```powershell shell-windows
> sshepherd status --elevate
> ```
>
> > [!NOTE]
> >
> > The UAC prompt names sshepherd, and the two lines below appear in this console once you approve it.
> >
> > No other console window opens, not even briefly.
>
> ```text expected-result __unverified__
> running (automatic) at \\.\pipe\openssh-ssh-agent
> ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
> ```

> [!TEARDOWN]
>
> No teardown is needed.

> [!NEXT]
>
> [03. Decline The Administrator Prompt](03-decline-the-administrator-prompt.md)
