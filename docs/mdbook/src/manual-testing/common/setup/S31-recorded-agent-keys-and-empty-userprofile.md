# S31. Recorded Agent Keys And Empty USERPROFILE Setup

> [!PURPOSE]
>
> Records the keys the agent holds, then points `USERPROFILE` at an empty folder, in this console only, so sshepherd finds no standard key files without your own being moved.

### 1. Let this console run the build as sshepherd

> [!WHY]
>
> The test types `sshepherd`, which a new console does not know.

> [!NOTE]
>
> Run this at the root of the sshepherd repository, the folder you built in [00. Before You Start](../../00-before-you-start/00-before-you-start.md).

```powershell shell-windows
Set-Alias sshepherd (Resolve-Path .\target\release\sshepherd.exe)
```

> [!WARNING]
>
> If it prints an error, this console is not at the root of the repository: change to it, then run this step again.

```text expected-result __unverified__
```

### 2. Record the keys the agent holds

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

### 3. Point USERPROFILE at an empty folder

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
> If it stopped because `sshepherd-test-home` is there, run the [T26. Recorded Agent Keys And Empty USERPROFILE Teardown](../teardown/T26-recorded-agent-keys-and-empty-userprofile.md), then start this setup again.

> [!EXPECTED]
>
> Two lines: `saved:`, a space, and your home folder; then `now:`, three spaces, and `sshepherd-test-home` in your temporary folder.
>
> Keep what it prints: the teardown is checked against the folder after `saved:`.
