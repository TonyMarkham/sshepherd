# 05. No Prompt When Already An Administrator

> [!PURPOSE]
>
> `--elevate`, given in a console that already has administrator rights, shows no UAC prompt and just runs the command.

> [!SETUP]
>
> [Administrator Console And Sole Agent](../common/setup/administrator-console-and-sole-agent.md)

### 1. Run status with elevate

> [!WHY]
>
> `status` changes nothing, so it shows the command runs without a prompt.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in the console the setup opened with **Run as administrator**, which already has the rights `--elevate` would ask for, not in an ordinary console.
>
> ```powershell shell-windows
> sshepherd status --elevate
> ```
>
> > [!NOTE]
> >
> > No UAC prompt appears, and the lines below print at once.
>
> ```text expected-result __unverified__
> running (automatic) at \\.\pipe\openssh-ssh-agent
> ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
> ```

> [!TEARDOWN]
>
> [Administrator Console And Sole Agent](../common/teardown/administrator-console-and-sole-agent.md)

> [!NEXT]
>
> [14. Other Agents](../14-other-agents/README.md)
