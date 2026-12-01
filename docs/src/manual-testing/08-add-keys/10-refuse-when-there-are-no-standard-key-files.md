# 10. Refuse When There Are No Standard Key Files

## Purpose

This test checks that `sshepherd keys add`, with no key named and none of the
standard key files `id_ed25519`, `id_ecdsa` and `id_rsa` in the `.ssh` folder,
refuses with an error naming the folder and `keys generate`, without running
`ssh-add`. It passes when the error matches, and the agent's keys are
unchanged.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console. No elevated rights are needed.

## Setup

sshepherd finds your `.ssh` folder inside the folder `USERPROFILE` names. So
that it finds no standard key files without your own being moved, this test
points `USERPROFILE` at an empty folder, in this console only. Your own files
are not touched, and every other console is unaffected.

### S1. Record the keys the agent holds

Record the keys the agent holds now, so step 2 can check they are unchanged.
Keep this output.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints one line for each key the agent holds, or
> `The agent has no identities.`

### S2. Point USERPROFILE at an empty folder

Save `USERPROFILE` in the variable `SSHEPHERD_TEST_USERPROFILE`, make the empty
folder `sshepherd-test-home` in your temporary folder, and point `USERPROFILE`
at it. This stops with an error, and changes nothing, if the folder or the
saved variable is left from an earlier run. Keep what it prints: Cleanup is
checked against the folder after `saved:`.

```powershell shell-windows
& {
    $testHome = "$env:TEMP\sshepherd-test-home"
    if (Test-Path $testHome) { throw "$testHome is left from an earlier run; run this test's Cleanup first" }
    if ($env:SSHEPHERD_TEST_USERPROFILE) { throw "SSHEPHERD_TEST_USERPROFILE is left from an earlier run; run this test's Cleanup first" }
    $env:SSHEPHERD_TEST_USERPROFILE = $env:USERPROFILE
    New-Item -ItemType Directory $testHome | Out-Null
    $env:USERPROFILE = $testHome
    "saved: $env:SSHEPHERD_TEST_USERPROFILE"
    "now:   $env:USERPROFILE"
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`, and your temporary
> folder in place of `C:\Users\tester\AppData\Local\Temp`.

> [!WARNING]
>
> If it stopped, run this test's Cleanup, then start this Setup again.

```text expected-result __reconstructed__
saved: C:\Users\tester
now:   C:\Users\tester\AppData\Local\Temp\sshepherd-test-home
```

## Procedure

### 1. Add with no key named

```powershell shell-windows
sshepherd keys add
```

> [!NOTE]
>
> Your temporary folder shows in place of `C:\Users\tester\AppData\Local\Temp`.
> The line ends with one code location in square brackets, which the box leaves
> out because its file, line and column change with the code.
>
> No passphrase is asked for, and there is no `ssh-add` output. The folder
> named below is `sshepherd-test-home\.ssh`, not your own `.ssh` folder. The
> line is on standard error.

```text expected-result __reconstructed__
no standard key files in C:\Users\tester\AppData\Local\Temp\sshepherd-test-home\.ssh; `sshepherd keys generate` makes one
```

### 2. Confirm with Windows that the agent's keys are unchanged

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints the same lines Setup recorded.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Put USERPROFILE back and delete the test folder

Point `USERPROFILE` back at the folder Setup saved, then delete the test
folder. The folder is deleted only if it is empty, as Setup made it, so
nothing else in it is ever lost. If there is no saved value, `USERPROFILE` is
left alone and this says so. Closing the console also puts `USERPROFILE` back,
but leaves the folder.

```powershell shell-windows
& {
    $testHome = "$env:TEMP\sshepherd-test-home"
    if ($env:SSHEPHERD_TEST_USERPROFILE) {
        $env:USERPROFILE = $env:SSHEPHERD_TEST_USERPROFILE
        Remove-Item Env:SSHEPHERD_TEST_USERPROFILE
    } else {
        Write-Warning "SSHEPHERD_TEST_USERPROFILE is missing, so USERPROFILE was left as it is"
    }
    if ((Test-Path $testHome) -and -not (Get-ChildItem $testHome -Force)) { Remove-Item $testHome }
}
```

> [!EXPECTED]
>
> This prints nothing, or, if there is no saved value, a warning that
> `SSHEPHERD_TEST_USERPROFILE` is missing.

### C2. Confirm USERPROFILE is back

Then confirm `USERPROFILE` is back.

```powershell shell-windows
$env:USERPROFILE
```

> [!NOTE]
>
> The folder below is the one Setup printed after `saved:`: your home folder
> shows in place of `C:\Users\tester`.

```text expected-result __reconstructed__
C:\Users\tester
```

### C3. Confirm the test folder is gone

Then confirm the test folder is gone. If this check prints `True`, something
was written into the test folder, so Cleanup kept it: look at what is there
before deleting it by hand.

```powershell shell-windows
Test-Path "$env:TEMP\sshepherd-test-home"
```

```text expected-result __reconstructed__
False
```

### C4. Next

Go on to [11. Add A Damaged Key File](11-add-a-damaged-key-file.md).
