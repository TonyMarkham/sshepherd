# 04. List Keys With A Stopped Agent

## Purpose

This test checks that `sshepherd keys list`, while the agent is stopped, still
lists the key files in your `.ssh` folder, gives the error that names
`sshepherd start` on standard error after them. It passes when the test key's
row shows as `not in agent`, and the stopped error follows the rows on
standard error.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) has passed.
- An ordinary console for Setup, the Procedure and Cleanup. The Procedure and
  Cleanup need no elevated rights. Setup stops the agent through `--elevate`
  and a UAC prompt.

## Setup

### S1. Record the agent and make the test key

Record the agent's state and startup type, so Cleanup can put the agent back,
then make the test key `sshepherd-test-ls`, with no passphrase, using Windows'
own `ssh-keygen`, so `keys list` has a known key file to list.

This stops with an error, and changes nothing, if a record from an earlier test
is still there, or if a file of the test key is already there. It also stops,
recording nothing, if the agent is not running with startup type Automatic, as
[Before You Start](../README.md#before-you-start) needs. If it stops, run the
Cleanup of the test that left the file or the agent that way, usually the last
test you ran whose Cleanup you did not finish, then run this again. Do not go
on if this stops.

Note the fingerprint it prints: the steps below show it in place of
`Tq7bW2xN9kLm4Zp0Rv6sYc3HdJ8fGu1aEo5iKwB2nQX`.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    $key = "$HOME\.ssh\sshepherd-test-ls"
    if (Test-Path $record) { throw "$record is left from an earlier test; run that test's Cleanup first" }
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    $service = Get-Service ssh-agent
    if ("$($service.Status) $($service.StartType)" -ne 'Running Automatic') { throw "the agent is $($service.Status) $($service.StartType), not Running Automatic as Before You Start needs; run the Cleanup of the last test whose Cleanup you did not finish" }
    "$($service.Status) $($service.StartType)" | Set-Content $record
    Get-Content $record
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test ls'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> The fingerprint after `SHA256:` is different for every new key.

```text expected-result __reconstructed__
Running Automatic
256 SHA256:Tq7bW2xN9kLm4Zp0Rv6sYc3HdJ8fGu1aEo5iKwB2nQX sshepherd test ls (ED25519)
```

### S2. Stop the agent

Stop the agent, so the test starts from a stopped agent.

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` can't use your keys until Cleanup
> starts the agent again.

> [!CAUTION]
>
> Stopping the service needs administrator rights. `--elevate` shows a UAC
> prompt: approve it. If you decline it, sshepherd prints
> `the administrator prompt was declined` and the agent is not stopped: stop
> the test there, and run its Cleanup.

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
not in agent  SHA256:Tq7bW2xN9kLm4Zp0Rv6sYc3HdJ8fGu1aEo5iKwB2nQX sshepherd test ls (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-ls
the SSH agent is stopped; run `sshepherd start` first
```

### 2. Check the stopped error is on standard error

`2>$null` hides what goes to standard error, so the
``the SSH agent is stopped; run `sshepherd start` first`` line does not show.

```powershell shell-windows
sshepherd keys list 2>$null
```

> [!NOTE]
>
> Your fingerprint and home folder show in place of the ones below. The box
> shows only the test key's row, but your own rows from step 1 print too, in
> the same order as there.

```text expected-result __reconstructed__
not in agent  SHA256:Tq7bW2xN9kLm4Zp0Rv6sYc3HdJ8fGu1aEo5iKwB2nQX sshepherd test ls (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-ls
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Put the agent back as Setup recorded

Put back the state Setup recorded: this starts the agent if it is not running,
then deletes the record. It needs no administrator rights, because the test
never changes the startup type, so it works in the ordinary test console. If
there is no record, this changes nothing and says so.

This stops, deleting nothing, if the startup type is not Automatic: then the
record belongs to another test that changed it. Leave the record, run the
Cleanup of the last test you ran whose Cleanup you did not finish, then run
this block again.

```powershell shell-windows
& {
    $ErrorActionPreference = 'Stop'
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (-not (Test-Path $record)) { Write-Warning "$record is missing, so there is nothing to put back"; return }
    if ("$((Get-Service ssh-agent).StartType)" -ne 'Automatic') { throw "the startup type is not Automatic, so $record is another test's: leave it, and run the Cleanup of the last test whose Cleanup you did not finish" }
    if ((Get-Service ssh-agent).Status -ne 'Running') { Start-Service ssh-agent }
    Remove-Item $record
}
```

> [!EXPECTED]
>
> Nothing is printed, unless there is no record, when a `WARNING:` line says
> so; or the agent takes a moment to start, when PowerShell prints a
> `WARNING: Waiting for service …` line; or the startup type is not
> Automatic, when it stops with the error described before it.

### C2. Confirm the agent is back as it was

Then confirm the agent is back as it was.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running Automatic
```

### C3. Remove the test key

Then take the test key out of the agent and delete its files. Files named
`sshepherd-test-…` are only ever made by these tests. The test never adds the
key, so `ssh-add` says it could not remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. If the agent is
not running, this stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-ls"
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    if (Test-Path "$key.pub") {
        if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the test key can't be removed from it; run ``sshepherd start``, then this block again" }
        & "$openssh\ssh-add.exe" -d "$key.pub"
        $fingerprint = (& "$openssh\ssh-keygen.exe" -lf "$key.pub").Split(' ')[1]
        if ((& "$openssh\ssh-add.exe" -l) -match [regex]::Escape($fingerprint)) { throw "the agent still holds $fingerprint, so the key files were kept" }
    }
    Remove-Item $key, "$key.pub" -ErrorAction SilentlyContinue
}
```

> [!EXPECTED]
>
> This prints one line from `ssh-add`, saying it removed the test key or
> could not remove it, or nothing if the test key's files are already gone.

### C4. Start the agent if C3 found it stopped

Only if C3 stopped with "the agent is not running", start the agent, then run
C3 again:

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C5. Confirm the test key's files are gone

Then confirm the test key's files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-ls", "$HOME\.ssh\sshepherd-test-ls.pub"
```

```text expected-result __reconstructed__
False
False
```

### C6. Next

Go on to [05. List Keys With A Disabled Agent](05-list-keys-with-a-disabled-agent.md).
