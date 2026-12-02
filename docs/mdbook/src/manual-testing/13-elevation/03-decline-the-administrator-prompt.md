# 03. Decline The Administrator Prompt

> [!PURPOSE]
>
> Declining the UAC prompt that `--elevate` shows is reported with an error saying so, and runs nothing.

> [!SETUP]
>
> [Ordinary Console And Recorded Agent](../common/setup/ordinary-console-and-recorded-agent.md)

### 1. Run stop with elevate, and decline the prompt

> [!WHY]
>
> `stop` is used so you can see the command did not run.

> [!CAUTION]
>
> Approving the prompt stops the agent, so `ssh` and `git` cannot use your keys until it starts again.
>
> If you approve it by mistake, go straight to the teardown, which starts the agent again, then run this test again from its setup.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt.
> >
> > Choose **No**: declining it is what this test checks.
>
> ```powershell shell-windows
> sshepherd stop --elevate
> ```
>
> > [!NOTE]
> >
> > The line ends with one code location in square brackets, which the box leaves out because its file, line and column change with the code.
>
> ```text expected-result __unverified__
> the administrator prompt was declined
> ```

### 2. Confirm with Windows that stop did not run

> [!WHY]
>
> This checks declining the prompt ran nothing.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __unverified__
 Status StartType
 ------ ---------
Running Automatic
```

> [!TEARDOWN]
>
> [Ordinary Console And Recorded Agent](../common/teardown/ordinary-console-and-recorded-agent.md)

> [!NEXT]
>
> [04. The Elevated Copy Sees Your Keys](04-elevated-copy-sees-your-keys.md)
