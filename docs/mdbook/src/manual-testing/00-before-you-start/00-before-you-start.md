# 00. Before You Start

> [!PURPOSE]
>
> Every test needs:
>
> - PowerShell 7.3 or later, the `pwsh` console: Windows PowerShell 5.1 and PowerShell before 7.3 drop empty arguments such as `-N ''`, which several tests pass to `ssh-keygen`.
> - An account in the Administrators group, so you can approve UAC prompts yourself, for every test: an elevated copy started with another account's credentials runs as that account, with a different `.ssh` folder and temporary folder, and the tests do not cover that. If step 2 of [01. Windows SSH Agent](01-windows-ssh-agent.md) shows the agent is not running and starting at boot, steps 3 and 4 there also need a console opened with **Run as administrator**.
> - The build, from step 1 below, and the page below for each SSH agent you test with.
>
> The tests change the machine's state.
>
> They stop and start the agent, so `ssh` and `git` cannot use your keys while it is stopped, and they change its startup type and who may stop it, and put both back.
>
> The [16. Config](../16-config/README.md) tests put a test file in place of your `~/.ssh/config`, and put yours back.
>
> They add and remove keys in the agent, and [08. Remove Every Key](../10-remove-keys/08-remove-every-key.md) and [09. Remove Every Key From An Empty Agent](../10-remove-keys/09-remove-every-key-from-an-empty-agent.md) remove your own keys as well as the test keys, then ask you to add yours back.
>
> They write files named `sshepherd-test-…` in your `.ssh` folder and your temporary folder.
>
> Each test's setup doc prepares what the test needs, and its teardown doc puts the machine back as the Before You Start pages left it.
>
> If a step fails, note it and go on to the next step: the steps after it still count.
>
> If you stop part way, go straight to the test's teardown doc and run it.
>
> Error messages end with a place in sshepherd's code in square brackets, such as `[crates\cli\src\commands\keys_command.rs:182:24]`.
>
> Include it in any report.
>
> An expected result with a marching red border, whose header says it is unverified, was worked out from sshepherd's code, not captured from a run.
>
> Only a real run shows whether an unverified expected result is right.
>
> When you run a step with one:
>
> - If the step did what it should, replace the block's contents with exactly what the run printed and remove `__unverified__` from its fence in the same edit, or report the output to Claude, who makes the edit.
> - If the step failed, report the failure and leave the block as it is.
>
> Never remove `__unverified__` alone: that would make the output look captured when it is not.
>
> Standard output and standard error both show in the console.
>
> To tell them apart, run the command again with `2>$null` on the end: whatever disappears was on standard error.

> [!IMPORTANT]
>
> Run these steps in order before the first test.
>
> Run them in an ordinary PowerShell 7 console, not one opened with **Run as administrator**.

### 1. Build the version under test

> [!WHY]
>
> So the tests run the current code, not an earlier build.

> [!NOTE]
>
> Run this at the root of the sshepherd repository.

```powershell shell-windows
cargo build --release
```

> [!NOTE]
>
> Cargo prints its progress first, such as `Compiling` lines, and the time on the `Finished` line varies between runs.

> [!WARNING]
>
> If it prints an `error:` line, the build failed: do not start the tests.

```text expected-result
    Finished `release` profile [optimized] target(s) in 1.16s
```

> [!NEXT]
>
> [01. Windows SSH Agent](01-windows-ssh-agent.md)
