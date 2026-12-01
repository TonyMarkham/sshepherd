# 01. Disable A Running Agent

## Purpose

This test checks that `sshepherd disable --elevate`, on a running agent, stops
it from starting but leaves it running with every key it holds, and says that
`sshepherd stop` stops it. It passes when the message matches,
`sshepherd status` and Windows show the agent running and disabled, and
Windows' `ssh-add` still lists the test key.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- [01. Report A Running Agent](../01-status/01-report-a-running-agent.md) has passed.
- No other SSH agent running: no Git for Windows `ssh-agent`, Pageant,
  1Password or Bitwarden SSH agent.
- No `IdentityAgent` line in `~/.ssh/config`. Setup checks this, and takes
  `SSH_AUTH_SOCK` out of this console if it is set.
- Your ordinary test console for Setup and the Procedure, not one opened with
  **Run as administrator**: if the last test's Cleanup had you open one, go
  back to the test console. Step 1 needs administrator rights, which it gets
  through `--elevate` and a UAC prompt. The first part of Cleanup needs a
  console opened with **Run as administrator**.

## Setup

### S1. Make sure no other agent setting is in use

`SSH_AUTH_SOCK` and an `IdentityAgent` setting would each change the
`ssh uses:` line in step 2. This takes `SSH_AUTH_SOCK` out of this console if
it is set, then checks that `ssh` has no `IdentityAgent` setting. A new console
gets `SSH_AUTH_SOCK` back if it is set for your account, so run the rest of
this test in this console. This stops with an error if `ssh` has an
`IdentityAgent` setting.

```powershell shell-windows
& {
    if ($env:SSH_AUTH_SOCK) { Remove-Item Env:SSH_AUTH_SOCK }
    if ($env:SSH_AUTH_SOCK) { throw "SSH_AUTH_SOCK is still set to $env:SSH_AUTH_SOCK" }
    if (& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent') { throw "ssh has an IdentityAgent setting; this test needs none" }
    'SSH_AUTH_SOCK is not set, and ssh has no IdentityAgent setting'
}
```

> [!WARNING]
>
> If the check stopped because of an `IdentityAgent` setting, do not go on: this
> test needs no `IdentityAgent` line in `~/.ssh/config`.

```text expected-result __reconstructed__
SSH_AUTH_SOCK is not set, and ssh has no IdentityAgent setting
```

### S2. Check that no test key is left from an earlier run

Check that no key file named `sshepherd-test-g` is left in your `.ssh` folder.
This changes nothing. It stops with an error if one is there, left by an
earlier run of this test or of
[01. Generate A Key In The .ssh Folder](../07-generate-keys/01-generate-a-key-in-the-ssh-folder.md),
which makes a key of the same name.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-g"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier run of Disable A Running Agent or Generate A Key In The .ssh Folder; run that test's Cleanup first" }
    'no sshepherd-test-g key files are there'
}
```

> [!WARNING]
>
> If it stopped, run the Cleanup of whichever of those two tests you ran last,
> then start this Setup again.

```text expected-result __reconstructed__
no sshepherd-test-g key files are there
```

### S3. Record the keys the agent holds

Record the keys the agent holds now, and keep the output: Cleanup checks the
agent against it.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> It prints one line for each key the agent holds, or
> `The agent has no identities.`

### S4. Record the agent's state and startup type

Record the agent's state and startup type, so Cleanup can put them back. This
stops with an error, and records nothing, if a record from an earlier test is
still there.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-agent.txt"
    if (Test-Path $record) { throw "$record is left from an earlier test; run that test's Cleanup first" }
    $service = Get-Service ssh-agent
    "$($service.Status) $($service.StartType)" | Set-Content $record
    Get-Content $record
}
```

> [!WARNING]
>
> If it stopped, do not go on to make the test key: run the Cleanup of the last
> test whose Cleanup you did not finish, then start this Setup again.

```text expected-result __reconstructed__
Running Automatic
```

### S5. Make the test key and add it to the agent

Make the test key `sshepherd-test-g`, with no passphrase, using Windows' own
`ssh-keygen`, and add it to the agent with Windows' own `ssh-add`, so the test
can show that disabling keeps it. Note the fingerprint the last line prints,
after `SHA256:`: step 4 looks for it. This block checks for the key files
again, and makes nothing if they are there, so it never writes over a key.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-g"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier run of Disable A Running Agent or Generate A Key In The .ssh Folder; run that test's Cleanup first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test g'
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" $key
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`, and your new key's
> fingerprint in place of the one after `SHA256:`, which is different for every
> new key.

> [!WARNING]
>
> If it stopped, this test's record is already written: run Cleanup, then start
> this Setup again.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-g (sshepherd test g)
256 SHA256:pR4wT8kXz2mN6vB0qL5sJ9hD3fG7cY1aE8uW2oK4iZQ sshepherd test g (ED25519)
```

## Procedure

### 1. Disable the running agent

> [!CAUTION]
>
> This stops the agent from starting, so once it stops it cannot start again
> until it is enabled. It keeps running, so `ssh` and `git` can still use your
> keys, but if it stops before Cleanup, they can't until Cleanup starts it
> again. Cleanup puts its startup type back.

> [!CAUTION]
>
> Changing the service's startup type needs administrator rights. `--elevate`
> shows a UAC prompt: approve it. If you press **No** instead, sshepherd prints
> `the administrator prompt was declined`, followed by one code location in
> square brackets, and changes nothing: stop the test there and
> go straight to Cleanup.

```powershell shell-windows
sshepherd disable --elevate
```

```text expected-result __reconstructed__
disabled the SSH agent; it keeps running until `sshepherd stop` stops it
```

### 2. Check what status reports

```powershell shell-windows
sshepherd status
```

> [!NOTE]
>
> There is no `next:` line, because a running agent can still be used.

```text expected-result __reconstructed__
running (disabled) at \\.\pipe\openssh-ssh-agent
ssh uses: the Windows ssh-agent service at \\.\pipe\openssh-ssh-agent
```

### 3. Confirm with Windows that the agent runs but is disabled

```powershell shell-windows
Get-Service ssh-agent | Select-Object Status, StartType
```

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running  Disabled
```

### 4. Confirm with Windows that the agent still holds the test key

List the keys the agent holds with Windows' own `ssh-add`, keeping only the
test key's line.

```powershell shell-windows
(& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l) -match 'sshepherd test g'
```

> [!NOTE]
>
> The fingerprint you noted in Setup shows in place of the one below.

```text expected-result __reconstructed__
256 SHA256:pR4wT8kXz2mN6vB0qL5sJ9hD3fG7cY1aE8uW2oK4iZQ sshepherd test g (ED25519)
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Put back the agent's state and startup type

Put back the state and startup type Setup recorded, then delete the record. If
there is no record, this changes nothing.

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

> [!NOTE]
>
> If Setup printed a different line, the table shows that state instead.

```text expected-result __reconstructed__
 Status StartType
 ------ ---------
Running Automatic
```

### C3. Remove the test key from the agent and delete its files

Close the administrator console. Back in the test console, take the test key
out of the agent, then delete its files. Files named `sshepherd-test-…` are
only ever made by these tests. If the agent does not hold the key, `ssh-add`
says it could not remove it, which is fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. Otherwise this
stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-g"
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

> [!WARNING]
>
> If it stopped with `the agent still holds …`, note that as a failure in your
> report, then run the block above again.

> [!EXPECTED]
>
> `ssh-add` prints one line starting `Identity removed:` that names the test
> key, or, if the agent did not hold it, a line saying it could not remove it.
> If the key files were already gone, nothing is printed.

### C4. Start the agent if C3 stopped because it is not running

Only if C3 stopped because the agent is not running, start the agent in the
test console, then run C3 again.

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
> If it lists a key Setup did not record, something other than this test added it
> while the test ran, since the removal block stops while the test key is still
> held: note which key it is in your report.

> [!EXPECTED]
>
> It prints the same lines Setup recorded.

### C6. Confirm the test key's files are gone

Then confirm the test key's files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-g", "$HOME\.ssh\sshepherd-test-g.pub"
```

```text expected-result __reconstructed__
False
False
```

### C7. Next

Go on to [02. Report A Disabled Agent](02-report-a-disabled-agent.md).
