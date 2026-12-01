# 01. List Key Files And Agent Keys

## Purpose

This test checks that `sshepherd keys list` shows one row for each key file in
your `.ssh` folder and one for each key the agent holds with no file there,
matched by fingerprint: `in agent` or `not in agent`, then the key's
fingerprint, comment and type, then its file or `(no matching key file)`. It
passes when the three test keys' rows match, and every fingerprint matches
what Windows' own tools print.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Record the keys the agent holds

Record the keys the agent holds now, so Cleanup can be checked against them.
Keep this output.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or `The agent has no identities.`

### S2. Make three test keys

Make three test keys with no passphrase, using Windows' own `ssh-keygen`:

- `sshepherd-test-l` in `.ssh`, which is not added to the agent;
- `sshepherd-test-m` in `.ssh`, which is added;
- `sshepherd-test-o` in your temporary folder, which is added, so the agent
  holds a key with no file in `.ssh`.

This stops with an error, and makes nothing, if a file of any of those names is
already there. If it stops, run the Cleanup of the test that left the file,
usually the last test you ran whose Cleanup you did not finish, then run this
again.

Note the three fingerprints it prints: the steps below show them in place of
the ones in the box.

```powershell shell-windows
& {
    $keygen = "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe"
    $sshAdd = "$env:SystemRoot\System32\OpenSSH\ssh-add.exe"
    $keys = "$HOME\.ssh\sshepherd-test-l", "$HOME\.ssh\sshepherd-test-m", "$env:TEMP\sshepherd-test-o"
    foreach ($key in $keys) {
        if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    }
    foreach ($key in $keys) {
        $name = (Split-Path $key -Leaf) -replace '^sshepherd-test-', 'sshepherd test '
        & $keygen -q -t ed25519 -f $key -N '' -C $name
    }
    & $sshAdd "$HOME\.ssh\sshepherd-test-m" "$env:TEMP\sshepherd-test-o"
    foreach ($key in $keys) { & $keygen -lf "$key.pub" }
}
```

> [!NOTE]
>
> The fingerprints are different for every new key, your home folder shows in
> place of `C:\Users\tester`, and your temporary folder in place of
> `C:\Users\tester\AppData\Local\Temp`.

```text expected-result __reconstructed__
Identity added: C:\Users\tester\.ssh\sshepherd-test-m (sshepherd test m)
Identity added: C:\Users\tester\AppData\Local\Temp\sshepherd-test-o (sshepherd test o)
256 SHA256:Fn6Pk1Yw8Ct3Zb5Mr0Ls9Qd2Vh7Jx4Ga1Ue6Ti3Oe8N sshepherd test l (ED25519)
256 SHA256:Wy2Rc7Na4Kt9Pb1Xs6Hm3Zq8Lv5Dj0Fg2Uo7Ei4Ta9S sshepherd test m (ED25519)
256 SHA256:Bk9Mq4Xt1Wc6Ns3Lz8Pv2Hd7Ry5Gj0Fa4Ue1Ti6Os9K sshepherd test o (ED25519)
```

## Procedure

### 1. List the keys

Show only the test keys' rows. Each test key's comment starts with
`sshepherd test`, and `2>$null` hides anything on standard error, which step 3
checks.

```powershell shell-windows
sshepherd keys list 2>$null | Select-String 'sshepherd test'
```

> [!NOTE]
>
> Your fingerprints and home folder show in place of the ones below.
>
> The status is padded to the width of `not in agent`, so `in agent` is
> followed by six spaces and every fingerprint lines up. Two spaces separate
> the status from the key, and the key from its file. The rows for files come
> first, then the row for the key only the agent holds.

```text expected-result __reconstructed__
not in agent  SHA256:Fn6Pk1Yw8Ct3Zb5Mr0Ls9Qd2Vh7Jx4Ga1Ue6Ti3Oe8N sshepherd test l (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-l
in agent      SHA256:Wy2Rc7Na4Kt9Pb1Xs6Hm3Zq8Lv5Dj0Fg2Uo7Ei4Ta9S sshepherd test m (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-m
in agent      SHA256:Bk9Mq4Xt1Wc6Ns3Lz8Pv2Hd7Ry5Gj0Fa4Ue1Ti6Os9K sshepherd test o (ssh-ed25519)  (no matching key file)
```

### 2. Check the whole list against Windows

List every key, your own included. Keep this output: you compare it with the
next command's.

```powershell shell-windows
sshepherd keys list
```

> [!EXPECTED]
>
> One row for each `.pub` file in your `.ssh` folder that can be read, showing
> its private key's path, or the `.pub` path when there is no private key
> beside it. Then one row for each key the agent holds that no file there
> matches.

Then list the keys the agent holds with Windows' own `ssh-add`. Check that
every key it lists has an `in agent` row with the same fingerprint in the list
above, and every other row there is `not in agent`.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, the two added test keys among them.

### 3. Check nothing goes to standard error

Show only what `keys list` prints on standard error. The result below holds
unless one of your own `.pub` files in `.ssh` cannot be read, which
[02. Skip A Damaged Key File](02-skip-a-damaged-key-file.md) covers.

```powershell shell-windows
sshepherd keys list 1>$null
```

> [!EXPECTED]
>
> Nothing is printed.

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the test keys

Take the two added test keys out of the agent, then delete all three test
keys' files. Files named `sshepherd-test-…` are only ever made by these tests.
If the agent does not hold a key, `ssh-add` says it could not remove it, which
is fine: `sshepherd-test-l` was never added.

The Windows agent keeps its keys while it is stopped, so each key's files are
deleted only once the agent is running and no longer holds that key. If the
agent is not running, this stops with a message and deletes nothing more.

```powershell shell-windows
& {
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    foreach ($key in "$HOME\.ssh\sshepherd-test-l", "$HOME\.ssh\sshepherd-test-m", "$env:TEMP\sshepherd-test-o") {
        if (Test-Path "$key.pub") {
            if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the test keys can't be removed from it; run ``sshepherd start``, then this block again" }
            & "$openssh\ssh-add.exe" -d "$key.pub"
            $fingerprint = (& "$openssh\ssh-keygen.exe" -lf "$key.pub").Split(' ')[1]
            if ((& "$openssh\ssh-add.exe" -l) -match [regex]::Escape($fingerprint)) { throw "the agent still holds $fingerprint, so the files of $key were kept" }
        }
        Remove-Item $key, "$key.pub" -ErrorAction SilentlyContinue
    }
}
```

> [!EXPECTED]
>
> This prints one line from `ssh-add` for each test key whose files are still
> there: that it removed `sshepherd-test-m` and `sshepherd-test-o`, and that
> it could not remove `sshepherd-test-l`. It prints nothing for a key whose
> files are already gone.

### C2. Start the agent if C1 found it stopped

Only if C1 stopped with "the agent is not running", start the agent, then run
C1 again:

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C3. Confirm the test keys' files are gone

Then confirm the test keys' files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-l", "$HOME\.ssh\sshepherd-test-l.pub", "$HOME\.ssh\sshepherd-test-m", "$HOME\.ssh\sshepherd-test-m.pub", "$env:TEMP\sshepherd-test-o", "$env:TEMP\sshepherd-test-o.pub"
```

```text expected-result __reconstructed__
False
False
False
False
False
False
```

### C4. Confirm the agent holds what it did before

Then confirm the agent holds what it did before.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines Setup recorded in S1.

### C5. Next

Go on to [02. Skip A Damaged Key File](02-skip-a-damaged-key-file.md).
