# 01. Prepare To Test

> [!PURPOSE]
>
> Every test needs:
>
> - A Windows machine with the OpenSSH Client optional feature, which provides the `ssh-agent` service and `C:\Windows\System32\OpenSSH\ssh-add.exe` and `ssh-keygen.exe`.
> - PowerShell 7.3 or later, the `pwsh` console, because Windows PowerShell 5.1 and PowerShell before 7.3 drop empty arguments such as `-N ''`, which several tests pass to `ssh-keygen`.
> - An account in the Administrators group, so you can approve UAC prompts yourself.
> - The steps below done: the build, the `sshepherd` alias in the console you run the tests in, and the agent running and starting at boot.
>
> These tests change the machine's state.
>
> They stop and start the agent, so `ssh` and `git` cannot use your keys while it is stopped.
>
> They change its startup type and put it back.
>
> They add and remove keys in the agent, and write files named `sshepherd-test-…` in your `.ssh` folder and your temporary folder.
>
> Each test's setup doc records what the test changes, and its teardown doc puts it back.
>
> If a step fails, note it and go on to the next step: the steps after it still count.
>
> If you stop part way, go straight to the test's teardown doc and run it.
>
> Some setup commands check first and stop with an error, changing nothing, when something is left from an earlier test or the machine is not in the state the test needs.
>
> If one does, stop that test there: do not run the rest of its setup doc, or any step of the test.
>
> If the setup doc changed anything before it stopped, run the test's teardown doc now.
>
> The error says what is wrong, and the warning after the command says what to do.
>
> Then start the setup doc again.
>
> Error messages end with a place in sshepherd's code in square brackets, such as `[crates\cli\src\commands\keys_command.rs:182:24]`.
>
> The file, line and column change as the code changes, so an expected result leaves the bracket out, and the note above it says so.
>
> Check that an error ends with exactly one such bracket unless the step says otherwise, and include it in any report.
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
> Otherwise, skip steps 4 and 5.

```text expected-result
 Status StartType
 ------ ---------
Running Automatic
```

### 4. Only if step 3 showed something else: make the agent start at boot, and start it

> [!WHY]
>
> Every test needs the agent running and starting at boot, and step 3 showed it isn't.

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
> >
> > Close it once this is done, and go back to your test console.
>
> ```powershell shell-windows
> Set-Service ssh-agent -StartupType Automatic; Start-Service ssh-agent
> ```
>
> > [!NOTE]
> >
> > If the agent takes a moment to start, PowerShell prints a `WARNING: Waiting for service …` line.
>
> ```text expected-result
> ```

### 5. Only if you did step 4: check the agent again

> [!WHY]
>
> This checks that step 4 put the agent in that state.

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
> [02. Status](../02-status/README.md)
