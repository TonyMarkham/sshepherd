# Recorded Agent Keys And Empty USERPROFILE Setup

> [!PURPOSE]
>
> Checks the console and the agent, records the keys the agent holds, then points `USERPROFILE` at an empty folder, in this console only, so sshepherd finds no standard key files without your own being moved.

### 1. Check your .ssh folder exists

> [!WHY]
>
> The test checks that sshepherd looks in `sshepherd-test-home`, not in your own `.ssh` folder, which this shows is there.

```powershell shell-windows
Test-Path "$HOME\.ssh"
```

```text expected-result __unverified__
True
```

### 2. Check the agent is running and enabled

> [!WHY]
>
> The tests need a running, enabled agent to add keys to.

```powershell shell-windows
sshepherd status
```

> [!WARNING]
>
> If the first line does not start with `running (automatic)`, do not go on: if `sshepherd-test-agent.txt` is in your temporary folder, an earlier test's teardown is not finished, and the second line of that file names it: run that teardown; otherwise put the agent back with steps 3 to 6 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md), then run this step again.

> [!EXPECTED]
>
> Its first line starts with `running (automatic)`.

### 3. Check SSH_AUTH_SOCK is not set

> [!WHY]
>
> Windows' `ssh-add`, which this setup and the test run, talks to the Windows agent only while `SSH_AUTH_SOCK` is not set.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

```text expected-result __unverified__
```

### 4. Record the keys the agent holds

> [!WHY]
>
> The test checks the agent's keys are unchanged against this list.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or `The agent has no identities.`
>
> Keep the output: it is checked against later.

### 5. Point USERPROFILE at an empty folder

> [!WHY]
>
> sshepherd finds your `.ssh` folder inside the folder `USERPROFILE` names, so an empty one has no standard key files.

> [!NOTE]
>
> This saves `USERPROFILE` in the variable `SSHEPHERD_TEST_USERPROFILE`, makes the empty folder `sshepherd-test-home` in your temporary folder, and points `USERPROFILE` at it.
>
> Your own files are not touched, and every other console is unaffected.
>
> It stops with an error, and changes nothing, if the folder or the saved variable is left from an earlier run.

```powershell shell-windows
& {
    $testHome = "$env:TEMP\sshepherd-test-home"
    if (Test-Path $testHome) { throw "$testHome is left from an earlier run; run this test's teardown first" }
    if ($env:SSHEPHERD_TEST_USERPROFILE) { throw "SSHEPHERD_TEST_USERPROFILE is left from an earlier run; run this test's teardown first" }
    $env:SSHEPHERD_TEST_USERPROFILE = $env:USERPROFILE
    New-Item -ItemType Directory $testHome | Out-Null
    $env:USERPROFILE = $testHome
    "saved: $env:SSHEPHERD_TEST_USERPROFILE"
    "now:   $env:USERPROFILE"
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-home` is there, run the [Recorded Agent Keys And Empty USERPROFILE Teardown](../teardown/recorded-agent-keys-and-empty-userprofile.md), then start this setup again.

> [!EXPECTED]
>
> Two lines: `saved:`, a space, and your home folder; then `now:`, three spaces, and `sshepherd-test-home` in your temporary folder.
>
> Keep what it prints: the teardown is checked against the folder after `saved:`.
