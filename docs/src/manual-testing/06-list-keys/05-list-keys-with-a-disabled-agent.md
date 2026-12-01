# 05. List Keys With A Disabled Agent

## Purpose

This test checks that `sshepherd keys list`, while the agent is stopped and
disabled, still lists the key files in your `.ssh` folder, gives the error
that names `sshepherd enable --elevate` on standard error after them. It
passes when the test key's row shows as `not in agent`, and the disabled error
follows the rows on standard error.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) has passed.
- [01. Disable A Running Agent](../04-enable-and-disable/01-disable-a-running-agent.md)
  has passed.
- An ordinary console for Setup and the Procedure. The Procedure needs no
  elevated rights. Setup disables and stops the agent through `--elevate` and
  two UAC prompts. The first part of Cleanup, which puts back the agent's
  startup type, needs a console opened with **Run as administrator**; the rest
  of Cleanup runs in the ordinary console.

## Setup

### S1. Record the agent and make the test key

Record the agent's state and startup type, so Cleanup can put them back, then
make the test key `sshepherd-test-ld`, with no passphrase, using Windows' own
`ssh-keygen`, so `keys list` has a known key file to list.

This stops with an error, and changes nothing, if a record from an earlier test
is still there, or if a file of the test key is already there. It also stops,
recording nothing, if the agent is not running with startup type Automatic, as
[Before You Start](../README.md#before-you-start) needs.

Note the fingerprint it prints: the steps below show it in place of
`Ma3vK8pQz1wR6tY0uB4nL9cX2sD7fH5jG3eW1oZ8iTk`.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    $key = "$HOME\.ssh\sshepherd-test-ld"
    if (Test-Path $record) { throw "$record is left from an earlier test; run that test's Cleanup first" }
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    $service = Get-Service ssh-agent
    if ("$($service.Status) $($service.StartType)" -ne 'Running Automatic') { throw "the agent is $($service.Status) $($service.StartType), not Running Automatic as Before You Start needs; run the Cleanup of the last test whose Cleanup you did not finish" }
    "$($service.Status) $($service.StartType)" | Set-Content $record
    Get-Content $record
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test ld'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> The fingerprint after `SHA256:` is different for every new key.

> [!WARNING]
>
> If it stopped, do not go on: run the Cleanup of the test that left the file
> or the agent that way, usually the last test you ran whose Cleanup you did
> not finish, then run the block above again.

```text expected-result __reconstructed__
Running Automatic
256 SHA256:Ma3vK8pQz1wR6tY0uB4nL9cX2sD7fH5jG3eW1oZ8iTk sshepherd test ld (ED25519)
```

### S2. Disable the agent

Disable the agent, then stop it, so the test starts from a stopped, disabled
agent.

> [!CAUTION]
>
> This disables and then stops the agent, so `ssh` and `git` can't use your
> keys until Cleanup starts the agent again.

> [!CAUTION]
>
> Disabling the service needs administrator rights. `--elevate` shows a UAC
> prompt: approve it. If you decline it, sshepherd prints
> `the administrator prompt was declined` and the agent is not disabled: stop
> the test there, and run its Cleanup.

```powershell shell-windows
sshepherd disable --elevate
```

```text expected-result __reconstructed__
disabled the SSH agent; it keeps running until `sshepherd stop` stops it
```

### S3. Stop the agent

> [!CAUTION]
>
> Stopping the service needs administrator rights too. `--elevate` shows a
> second UAC prompt: approve it. If you decline it, sshepherd prints
> `the administrator prompt was declined` and the agent is left disabled but
> still running: stop the test there, and run its Cleanup.

```powershell shell-windows
sshepherd stop --elevate
```

```text expected-result __reconstructed__
stopped the SSH agent; its keys are kept, and come back when it starts
```

## Procedure

### 1. List the keys

```powershell shell-windows
sshepherd keys list
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`, and your key's
> fingerprint in place of the one below. The box shows only the test key's row
> and the error line, but each of your own `.pub` files in `.ssh` also prints a
> row starting `not in agent`, sorted by path with the test key's row. If one
> of your own `.pub` files cannot be read, a `skipped …` line for it comes
> after the rows. The error line comes last.
>
> The error line ends with one code location in square brackets, which the box
> leaves out because its file, line and column change with the code.

```text expected-result __reconstructed__
not in agent  SHA256:Ma3vK8pQz1wR6tY0uB4nL9cX2sD7fH5jG3eW1oZ8iTk sshepherd test ld (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-ld
the SSH agent is disabled; run `sshepherd enable --elevate` first
```

### 2. Check the disabled error is on standard error

`2>$null` hides what goes to standard error, so the
``the SSH agent is disabled; run `sshepherd enable --elevate` first`` line
does not show.

```powershell shell-windows
sshepherd keys list 2>$null
```

> [!NOTE]
>
> Your fingerprint and home folder show in place of the ones below. The box
> shows only the test key's row, but your own rows from step 1 print too, in
> the same order as there.

```text expected-result __reconstructed__
not in agent  SHA256:Ma3vK8pQz1wR6tY0uB4nL9cX2sD7fH5jG3eW1oZ8iTk sshepherd test ld (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-ld
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Put the agent back as Setup recorded

Put back the state and startup type Setup recorded, then delete the record. If
there is no record, this changes nothing and says so.

> [!CAUTION]
>
> This does not work in an ordinary console: the service commands fail, such
> as `Set-Service` with `Access is denied`, and nothing is put back. Open a
> PowerShell 7 console with **Run as administrator**, and run this there.
> Opening it shows a UAC prompt: approve it. If you decline it, nothing is put
> back, so do not run any other test until you have run this in a console
> opened with **Run as administrator**. It does not use `sshepherd`, so that
> console needs no alias.

```powershell shell-windows
& {
    $ErrorActionPreference = 'Stop'
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so there is nothing to put back"; return }
    $status, $startType = (Get-Content $record) -split ' '
    if ($status -eq 'Running') {
        Set-Service ssh-agent -StartupType Manual
        Start-Service ssh-agent
    } else {
        Stop-Service ssh-agent
    }
    Set-Service ssh-agent -StartupType $startType
    Remove-Item $record
}
```

> [!EXPECTED]
>
> Nothing is printed, unless there is no record, when a `WARNING:` line says
> so, or the agent takes a moment to start or stop, when PowerShell prints a
> `WARNING: Waiting for service …` line.

### C2. Confirm the agent is back as it was

Then confirm the agent is back as it was.

> [!CAUTION]
>
> Run this in the same **Run as administrator** console as C1.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running Automatic
```

### C3. Remove the test key

Close the administrator console. Back in the ordinary test console, take the
test key out of the agent and delete its files. Files named `sshepherd-test-…`
are only ever made by these tests. The test never adds the key, so `ssh-add`
says it could not remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. If the agent is
not running, this stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-ld"
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    if (Test-Path "$key.pub") {
        if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the test key can't be removed from it; run the first block of this Cleanup in the administrator console, then this block again" }
        & "$openssh\ssh-add.exe" -d "$key.pub"
        $fingerprint = (& "$openssh\ssh-keygen.exe" -lf "$key.pub").Split(' ')[1]
        if ((& "$openssh\ssh-add.exe" -l) -match [regex]::Escape($fingerprint)) { throw "the agent still holds $fingerprint, so the key files were kept" }
    }
    Remove-Item $key, "$key.pub" -ErrorAction SilentlyContinue
}
```

> [!WARNING]
>
> If it stopped because the agent is not running, C1 has not put the agent back
> yet, and `sshepherd start` would fail while the agent is still disabled: run
> C1 in the administrator console, check with C2's `Get-Service` there that the
> agent is back as Setup recorded, then run the block above again in the test
> console.

> [!EXPECTED]
>
> This prints one line from `ssh-add`, saying it removed the test key or
> could not remove it, or nothing if the test key's files are already gone.

### C4. Confirm the test key's files are gone

Then confirm the test key's files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-ld", "$HOME\.ssh\sshepherd-test-ld.pub"
```

```text expected-result __reconstructed__
False
False
```

### C5. Next

Go on to [07. Generate Keys](../07-generate-keys/README.md).
