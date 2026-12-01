# 07. Generate Without A Running Agent

## Purpose

This test checks that `sshepherd keys generate` makes a key while the agent is
stopped, because making a key does not need the agent, and that it leaves the
agent stopped. It passes when sshepherd prints its four lines, both key files
exist, and Windows still shows the agent stopped.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [01. Generate A Key In The .ssh Folder](01-generate-a-key-in-the-ssh-folder.md) and
  [02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) have
  passed.
- An ordinary console for Setup, the Procedure and Cleanup. Setup stops the
  agent with `--elevate`, which shows a UAC prompt. The Procedure and Cleanup
  need no elevated rights.

## Setup

### S1. Check the names are free and record the agent's state

Check that the test key's names are free, then record the agent's state and
startup type, so Cleanup can put the agent back. This stops with an error, and
records nothing, if a record from an earlier test is still there, or if a file
of the test key is already there. It also stops, recording nothing, if the
agent is not running with startup type Automatic, as
[Before You Start](../README.md#before-you-start) needs.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    $key = "$HOME\.ssh\sshepherd-test-s"
    if (Test-Path $record) { throw "$record is left from an earlier test; run that test's Cleanup first" }
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    $service = Get-Service ssh-agent
    if ("$($service.Status) $($service.StartType)" -ne 'Running Automatic') { throw "the agent is $($service.Status) $($service.StartType), not Running Automatic as Before You Start needs; run the Cleanup of the last test whose Cleanup you did not finish" }
    "$($service.Status) $($service.StartType)" | Set-Content $record
    Get-Content $record
}
```

> [!WARNING]
>
> If it stopped, do not go on: run the Cleanup of the test that left the file
> or the agent that way, usually the last test you ran whose Cleanup you did
> not finish, then run the block above again.

```text expected-result __reconstructed__
Running Automatic
```

### S2. Stop the agent

Stop the agent.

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

### 1. Check the agent is stopped

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status
```

```text expected-result __reconstructed__
 Status
 ------
Stopped
```

### 2. Generate a key

Press Enter without typing at both of `ssh-keygen`'s passphrase prompts.

```powershell shell-windows
sshepherd keys generate sshepherd-test-s --comment "sshepherd test s"
```

> [!NOTE]
>
> The fingerprint is different for every new key, and your home folder shows
> in place of `C:\Users\tester`.

`ssh-keygen` prints these lines first:

```text expected-result __reconstructed__
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tester\.ssh\sshepherd-test-s
Your public key has been saved in C:\Users\tester\.ssh\sshepherd-test-s.pub
The key fingerprint is:
SHA256:Td8Kp3Wn6Xc1Fb9Mz4Qv7Ls2Hj5Ry0Ge8Ua3Ni6Ok1E sshepherd test s
The key's randomart image is:
```

> [!NOTE]
>
> After the lines above, `ssh-keygen` prints an 11-line randomart picture,
> which is different for every key, and then sshepherd prints the lines below.
> No error about the agent appears.

These are sshepherd's four lines:

```text expected-result __reconstructed__
created SHA256:Td8Kp3Wn6Xc1Fb9Mz4Qv7Ls2Hj5Ry0Ge8Ua3Ni6Ok1E sshepherd test s (ssh-ed25519)
  private key, keep it secret: C:\Users\tester\.ssh\sshepherd-test-s
  public key, give it to servers and sites such as GitHub: C:\Users\tester\.ssh\sshepherd-test-s.pub
  next: run `sshepherd keys add C:\Users\tester\.ssh\sshepherd-test-s`
```

### 3. Check both key files exist

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-s", "$HOME\.ssh\sshepherd-test-s.pub"
```

```text expected-result __reconstructed__
True
True
```

### 4. Confirm with Windows that the agent is still stopped

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status
```

> [!NOTE]
>
> Making the key did not start the agent.

```text expected-result __reconstructed__
 Status
 ------
Stopped
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Put back the agent's recorded state

First put back the state Setup recorded, so the agent is running again before
the test key is removed from it: this starts the agent if it is not running,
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

### C3. Remove the test key from the agent and delete its files

Then remove the test key. Take it out of the agent, in case a failure added
it, then delete its files. Files named `sshepherd-test-…` are only ever made by
these tests. If the agent does not hold the key, `ssh-add` says it could not
remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. If the agent is
not running, this stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-s"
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

### C4. Start the agent, only if C3 stopped

Only if C3 stopped with "the agent is not running", start the agent, then run
C3 again:

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C5. Confirm the files are gone

Then confirm the files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-s", "$HOME\.ssh\sshepherd-test-s.pub"
```

```text expected-result __reconstructed__
False
False
```

### C6. Next

Go on to [08. Refuse An Existing Key File](08-refuse-an-existing-key-file.md).
