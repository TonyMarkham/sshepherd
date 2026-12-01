# 13. Keys Survive A Restart

## Purpose

This test checks the promise `keys add` and `stop` both make on Windows: the
agent keeps a key it was given until `keys remove` removes it, so the key is
still there after the agent stops and starts again. It passes when, after
`sshepherd stop --elevate` and `sshepherd start`, `sshepherd keys list` shows
the test key `in agent`, and Windows' `ssh-add -l` lists exactly the keys the
agent held before the restart.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [01. Add By Private Key File](01-add-by-private-key-file.md),
  [02. Stop A Running Agent](../03-start-and-stop/02-stop-a-running-agent.md) and
  [04. Start A Stopped Agent](../03-start-and-stop/04-start-a-stopped-agent.md) have
  passed.
- An ordinary console. Step 2 needs administrator rights, which it gets
  through `--elevate` and a UAC prompt. Setup and Cleanup need no elevated
  rights.

## Setup

### S1. Record the keys the agent holds

Record the keys the agent holds now, so Cleanup can be checked against them.
Keep this output.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints one line for each key the agent holds, or
> `The agent has no identities.`

### S2. Record the agent's state and startup type

Record the agent's state and startup type, so Cleanup can put them back. This
first checks that nothing is left from an earlier test: the record, or the test
key's files. If either is there, it stops with an error, and records and
changes nothing. It also stops, recording nothing, if the agent is not running
with startup type Automatic, as
[Before You Start](../README.md#before-you-start) needs.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    $key = "$HOME\.ssh\sshepherd-test-r"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    if (Test-Path $record) { throw "$record is left from an earlier test; run that test's Cleanup first" }
    $service = Get-Service ssh-agent
    if ("$($service.Status) $($service.StartType)" -ne 'Running Automatic') { throw "the agent is $($service.Status) $($service.StartType), not Running Automatic as Before You Start needs; run the Cleanup of the last test whose Cleanup you did not finish" }
    "$($service.Status) $($service.StartType)" | Set-Content $record
    Get-Content $record
}
```

> [!WARNING]
>
> If it stopped, do not go on: run the Cleanup of the last test you ran whose
> Cleanup you did not finish, then start this Setup again.

```text expected-result __reconstructed__
Running Automatic
```

### S3. Make the test key and add it to the agent

Make the test key `sshepherd-test-r`, with no passphrase, using Windows' own
`ssh-keygen`, then add it to the agent with Windows' own `ssh-add`. This stops
with an error, and makes nothing, if a file of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-r"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test r'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`.

> [!WARNING]
>
> If it stopped, run this test's Cleanup, then start this Setup again.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-r (sshepherd test r)
```

## Procedure

### 1. Record the keys the agent holds before the restart

Keep this output: step 5 compares against it. Note the fingerprint on the line
ending in `sshepherd test r (ED25519)`: step 4 shows it in place of
`Dq9tWk2nRb6vYe1mHs4cLa7xJo0gZu3fPi8kNw5hTrE`.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints one line for each key the agent holds, including one ending in
> `sshepherd test r (ED25519)`.

### 2. Stop the agent

> [!CAUTION]
>
> This stops the agent, so `ssh` and `git` cannot use your keys until step 3
> starts it again. If you stop the test before step 3, Cleanup starts it again,
> as Setup recorded it.

> [!CAUTION]
>
> Stopping the service needs administrator rights. `--elevate` shows a UAC
> prompt: approve it. If you decline it, sshepherd prints
> `the administrator prompt was declined`, followed by a code location, and
> the agent keeps running: run this step again and approve the
> prompt, or, to stop the test here, go straight to Cleanup.

```powershell shell-windows
sshepherd stop --elevate
```

```text expected-result __reconstructed__
stopped the SSH agent; its keys are kept, and come back when it starts
```

### 3. Start the agent

Starting the service needs no administrator rights.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### 4. Check keys list shows the test key in the agent

```powershell shell-windows
sshepherd keys list | Select-String 'sshepherd-test-r$'
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`, and your key's
> fingerprint, the one in step 1, in place of the one below. `Select-String`
> filters only standard output, so if one of your own `.pub` files cannot be
> read, a `skipped …` line for it shows too.

```text expected-result __reconstructed__
in agent      SHA256:Dq9tWk2nRb6vYe1mHs4cLa7xJo0gZu3fPi8kNw5hTrE sshepherd test r (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-r
```

### 5. Confirm with Windows that the agent holds the same keys

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints exactly the lines step 1 recorded.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

This test only stopped and started the agent, and never changed its startup
type, so Cleanup runs in the ordinary test console and needs no administrator
rights.

### C1. Start the agent and delete the record

Start the agent if it is not running, then delete the record Setup made. If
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

Then take the test key out of the agent, and delete its files. Files named
`sshepherd-test-…` are only ever made by these tests. If the agent does not
hold the key, `ssh-add` says it could not remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-r"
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
> This prints one line from `ssh-add`, saying it removed the test key or could
> not remove it, or nothing if the test key's files are already gone.

### C4. Start the agent if C3 stopped

Only if C3 stopped because the agent is not running, start the agent, then
run C3 again.

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C5. Confirm the agent holds what it did before

Then confirm the agent holds what it did before.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!WARNING]
>
> If the agent lists a key Setup did not record, something other than this test
> added it while the test ran, since the removal block in C3 stops while the
> test key is still held: note which key it is in your report.

> [!EXPECTED]
>
> This prints the same lines Setup recorded, with no line for
> `sshepherd test r`.

### C6. Confirm the test key's files are gone

Then confirm the test key's files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-r", "$HOME\.ssh\sshepherd-test-r.pub"
```

```text expected-result __reconstructed__
False
False
```

### C7. Next

Go on to [09. Add A New Key](../09-add-new-key/README.md).
