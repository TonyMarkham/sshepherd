# 11. Add A Damaged Key File

> [!CAUTION]
>
> **Step 1 can't pass yet.** The rules for every feature in PLAN.md require an
> error to say what went wrong and what to do, and to end with one code
> location. For a damaged `.pub`, `keys add` today prints the message
> `keys list` uses when it skips a file, which says nothing about what to do,
> followed by two code locations. Run step 1 anyway, and the steps after it.
> Its box shows what sshepherd prints today, so record step 1 as failed even
> when your output matches the box.

## Purpose

This test checks that `sshepherd keys add`, given a key whose `.pub` file is
not a public key, refuses with an error that names the file, says what is
wrong with it and what to do, and ends with one code location, without running
`ssh-add`. It passes when the error is worded that way, and the agent's keys
are unchanged.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Record the keys the agent holds

Record the keys the agent holds now, so step 3 can check they are unchanged.
Keep this output.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints one line for each key the agent holds, or
> `The agent has no identities.`

### S2. Make the damaged key pair

Make a damaged key pair named `sshepherd-test-add-damaged`: a `.pub` file that
is not a public key, and a private key file beside it, so sshepherd gets as far
as reading the `.pub`. This stops with an error, and makes nothing, if a file
of that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-add-damaged"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    Set-Content "$key.pub" 'not a key'
    Set-Content $key 'x'
    Get-ChildItem "$key*" | Select-Object Name
}
```

> [!WARNING]
>
> If it stopped, run the Cleanup of the last test you ran whose Cleanup you did
> not finish, then start this Setup again.

```text expected-result __reconstructed__
Name
----
sshepherd-test-add-damaged
sshepherd-test-add-damaged.pub
```

## Procedure

### 1. Add the damaged key

> [!CAUTION]
>
> This step can't pass yet. To pass, it would print one error line on standard
> error that names the file `sshepherd-test-add-damaged.pub` in your `.ssh`
> folder by its full path, says the file could not be read as a public key and what to do about it, and ends
> with exactly one code location in square brackets. The definition of
> `keys add` gives no wording for this case. Today sshepherd prints the message
> `keys list` uses when it skips a file, which makes no sense for an add,
> followed by two code locations. Run it anyway, and go on to the steps after
> it.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-add-damaged"
```

> [!NOTE]
>
> The box shows what sshepherd prints today, not what the definition requires.
> Your home folder shows in place of `C:\Users\tester`. The line ends with two
> code locations in square brackets, which the box leaves out because their
> file, line and column change with the code.
>
> No passphrase is asked for, and there is no `ssh-add` output. The line below
> is on standard error.

```text expected-result __reconstructed__
skipped C:\Users\tester\.ssh\sshepherd-test-add-damaged.pub: it is not an OpenSSH public key file
```

### 2. Check the error is on standard error

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-add-damaged" 2>$null
```

> [!EXPECTED]
>
> This prints nothing, because the error goes to standard error.

### 3. Confirm with Windows that the agent's keys are unchanged

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> This prints the same lines Setup recorded.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Delete the damaged files

Delete the damaged files. Files named `sshepherd-test-…` are only ever made by
these tests, and nothing was added to the agent.

```powershell shell-windows
Remove-Item "$HOME\.ssh\sshepherd-test-add-damaged", "$HOME\.ssh\sshepherd-test-add-damaged.pub" -ErrorAction SilentlyContinue
```

> [!EXPECTED]
>
> This prints nothing.

### C2. Confirm the damaged files are gone

Then confirm both are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-add-damaged", "$HOME\.ssh\sshepherd-test-add-damaged.pub"
```

```text expected-result __reconstructed__
False
False
```

### C3. Next

Go on to [12. Add Refuses Without A Terminal](12-add-refuses-without-a-terminal.md).
