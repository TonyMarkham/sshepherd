# 07. A Removal Survives A Restart

## Purpose

This test checks the promise in `keys remove`'s output, that a removed key
won't come back when the agent restarts. The Windows agent keeps its keys
across restarts, so a removal must be permanent too. It passes when a key
removed with `sshepherd keys remove` is still missing from the agent after the
agent is stopped and started again.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [03. Remove By Key File](03-remove-by-key-file.md) has passed.
- [02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) and
  [04. Start A Stopped Agent](../03-start-and-stop/04-start-a-stopped-agent.md) have
  passed.
- An ordinary console. Step 3 needs administrator rights, which it gets
  through `--elevate` and a UAC prompt.

## Setup

### S1. Record the agent's state and startup type

Record the agent's state and startup type, so Cleanup can put them back. This
first checks that nothing is left from an earlier test: it stops with an error,
and records nothing, if a record of the agent from an earlier test is still
there, or a test key file named `sshepherd-test-rs`. It also stops, recording
nothing, if the agent is not running with startup type Automatic, as
[Before You Start](../README.md#before-you-start) needs.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    $key = "$HOME\.ssh\sshepherd-test-rs"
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
> If it stopped, nothing has been changed: run the Cleanup of the test that
> left it, usually the last test whose Cleanup you did not finish, then start
> this Setup again.

```text expected-result __reconstructed__
Running Automatic
```

### S2. Record the keys the agent holds

Record the keys the agent holds now, so the test and Cleanup can be checked
against them. Keep what this prints.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or
> `The agent has no identities.`

### S3. Make the test key and add it to the agent

Make the test key `sshepherd-test-rs`, with no passphrase, using Windows' own
`ssh-keygen`, and add it to the agent with Windows' own `ssh-add`. The last
line this prints holds the new key's fingerprint, after `SHA256:`. Note it, to
compare with the `removed` line in step 1 and the `keys list` line in step 6.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rs"
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test rs'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`. The fingerprint after
> `SHA256:` is different for every new key: yours shows in place of
> `Mv2Qy6Tb1Xh9Ka4Wn8Re3Jc7Lz5Fs0Gd2Pu6Ii9Oo3U`, and the steps below show this
> one in place of yours.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-rs (sshepherd test rs)
256 SHA256:Mv2Qy6Tb1Xh9Ka4Wn8Re3Jc7Lz5Fs0Gd2Pu6Ii9Oo3U sshepherd test rs (ED25519)
```

## Procedure

### 1. Remove the test key

```powershell shell-windows
sshepherd keys remove "$HOME\.ssh\sshepherd-test-rs"
```

> [!NOTE]
>
> Your key's fingerprint shows in place of the one below.

```text expected-result __reconstructed__
removed SHA256:Mv2Qy6Tb1Xh9Ka4Wn8Re3Jc7Lz5Fs0Gd2Pu6Ii9Oo3U sshepherd test rs (ssh-ed25519); it won't come back when the agent restarts
```

### 2. Confirm with Windows that the agent no longer holds it

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines Setup recorded before the test key was made, with no line for
> `sshepherd test rs`.

### 3. Stop the agent

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` cannot use your keys until the next
> step starts it. Cleanup puts the agent back as Setup recorded it.

> [!CAUTION]
>
> Stopping the service needs administrator rights. `--elevate` shows a UAC
> prompt: approve it. If you decline it, sshepherd prints
> `the administrator prompt was declined`, ending with one code location in
> square brackets, and stops nothing, so the agent keeps running:
> run this step again and approve the prompt.

```powershell shell-windows
sshepherd stop --elevate
```

```text expected-result __reconstructed__
stopped the SSH agent; its keys are kept, and come back when it starts
```

### 4. Start the agent

Starting the service needs no administrator rights.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### 5. Confirm with Windows that the removed key stayed out

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines Setup recorded before the test key was made. Your own keys
> are back, and there is no line for `sshepherd test rs`.

### 6. Confirm keys list shows the key file only

`2>$null` hides the note `keys list` adds on standard error when the agent
holds no keys, which happens here if Setup printed
`The agent has no identities.`.

```powershell shell-windows
sshepherd keys list 2>$null | Select-String 'sshepherd-test-rs'
```

> [!NOTE]
>
> Your home folder and fingerprint show in place of the ones below.

```text expected-result __reconstructed__
not in agent  SHA256:Mv2Qy6Tb1Xh9Ka4Wn8Re3Jc7Lz5Fs0Gd2Pu6Ii9Oo3U sshepherd test rs (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-rs
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Put the agent back and delete the record

This starts the agent if it is not running, then deletes the record. It needs
no administrator rights, because this test only stopped and started the agent
and never changed its startup type, so it runs in the same ordinary console as
the test. If there is no record, this changes nothing and says so. This comes
first, so the agent is running for the key cleanup below.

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

### C2. Remove the test key and delete its files

Then take the test key out of the agent, in case the test failed before
removing it, and delete its files. Files named `sshepherd-test-…` are only
ever made by these tests. If the agent does not hold the key, `ssh-add` says
it could not remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-rs"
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
> `ssh-add` prints a line starting `Identity removed:` with the test key's
> file, or, if the agent did not hold the key, a line starting
> `Could not remove identity`. If the test key's files are already gone,
> nothing is printed.

### C3. Start the agent if it is not running

Only if C2 stopped because the agent is not running: start the agent, then
run C2 again.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C4. Confirm the agent and its keys are back as they were

Then confirm the agent and its keys are back as they were.

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running Automatic
```

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines Setup recorded before the test key was made.

### C5. Confirm the test key's files are gone

Then confirm the test key's files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-rs", "$HOME\.ssh\sshepherd-test-rs.pub"
```

```text expected-result __reconstructed__
False
False
```

### C6. Next

Go on to [08. Remove Every Key](08-remove-every-key.md).
