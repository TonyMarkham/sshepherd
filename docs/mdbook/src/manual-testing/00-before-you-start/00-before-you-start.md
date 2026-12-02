# 00. Before You Start

> [!PURPOSE]
>
> Every test needs:
>
> - A Windows machine with the OpenSSH Client optional feature, which provides the `ssh-agent` service and `C:\Windows\System32\OpenSSH\ssh-add.exe` and `ssh-keygen.exe`.
> - PowerShell 7.3 or later, the `pwsh` console: Windows PowerShell 5.1 and PowerShell before 7.3 drop empty arguments such as `-N ''`, which several tests pass to `ssh-keygen`.
> - An account in the Administrators group, so you can approve UAC prompts yourself, for every test: an elevated copy started with another account's credentials runs as that account, with a different `.ssh` folder and temporary folder, and the tests do not cover that. If step 3 below shows the agent is not running and starting at boot, steps 4 and 5 also need a console opened with **Run as administrator**.
> - The steps below done: the build, the `sshepherd` alias in the console you run the tests in, and the agent running and starting at boot.
>
> If the agent is not already running and starting at boot, steps 4 and 5 below make it start at boot and start it.
>
> That change stays after the tests: no doc puts the agent back.
>
> The tests change the machine's state.
>
> They stop and start the agent, so `ssh` and `git` cannot use your keys while it is stopped, and they change its startup type and put it back.
>
> They add and remove keys in the agent, and [08. Remove Every Key](../10-remove-keys/08-remove-every-key.md) and [09. Remove Every Key From An Empty Agent](../10-remove-keys/09-remove-every-key-from-an-empty-agent.md) remove your own keys as well as the test keys, then ask you to add yours back.
>
> They write files named `sshepherd-test-…` in your `.ssh` folder and your temporary folder.
>
> Each test's setup doc records what the test changes, and its teardown doc puts it back.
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
>
> This is the console you run the tests in.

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

### 2. Let this console run the build as sshepherd

> [!WHY]
>
> So every test can type `sshepherd` instead of `.\target\release\sshepherd.exe`.

> [!NOTE]
>
> Run this at the root of the repository.
>
> The alias lasts until you close the console, so in every new console a test opens, change to the root of the repository and run this again.

```powershell shell-windows
Set-Alias sshepherd (Resolve-Path .\target\release\sshepherd.exe)
```

```text expected-result
```

### 3. Check that the agent is running and starts at boot

> [!WHY]
>
> Every test assumes the agent is running and starts at boot.

> [!NOTE]
>
> Windows installs the agent Disabled, so on a machine that has never used it, this shows something else.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!WARNING]
>
> If it shows anything other than `Running Automatic`, do step 4.
>
> Otherwise, skip steps 4, 5 and 6.
>
> Keep what it shows: steps 4 and 5 change it, and no doc puts it back.

```text expected-result
 Status StartType
 ------ ---------
Running Automatic
```

### 4. Only if step 3 showed something else: make the agent start at boot

> [!WHY]
>
> Every test needs the agent starting at boot.

> [!CAUTION]
>
> This change, and starting the agent in step 5, stay after the tests.
>
> No doc puts the agent back to what step 3 showed.

> [!WARNING]
>
> If you decline the UAC prompt, nothing changes, and the tests can't start until you have run this in a console opened with **Run as administrator**.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Open a PowerShell 7 console with **Run as administrator**, approve the UAC prompt, and run this there.
> >
> > It does not use `sshepherd`, so that console needs no alias.
>
> ```powershell shell-windows
> Set-Service ssh-agent -StartupType Automatic
> ```
>
> ```text expected-result
> ```

### 5. Only if step 3 showed something else: start the agent

> [!WHY]
>
> Every test needs the agent running.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in the console you opened with **Run as administrator** in step 4.
> >
> > Close it once this is done, and go back to your test console.
>
> ```powershell shell-windows
> Start-Service ssh-agent
> ```
>
> > [!NOTE]
> >
> > If the agent takes a moment to start, PowerShell prints a `WARNING: Waiting for service …` line.
>
> ```text expected-result
> ```

### 6. Only if you did steps 4 and 5: check the agent again

> [!WHY]
>
> This checks that steps 4 and 5 put the agent in that state.

> [!NOTE]
>
> Run this in your test console.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

> [!WARNING]
>
> If it still shows anything else, do not start the tests.

```text expected-result
 Status StartType
 ------ ---------
Running Automatic
```

> [!NEXT]
>
> [01. Status](../01-status/README.md)
