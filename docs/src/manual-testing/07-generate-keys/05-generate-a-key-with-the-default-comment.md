# 05. Generate A Key With The Default Comment

## Purpose

This test checks that `sshepherd keys generate` with no `--comment` leaves the
comment to `ssh-keygen`, which uses your user and computer name. It passes when
the first line shows that comment, and Windows' `ssh-keygen` reads the same
comment from the file.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- [01. Generate A Key In The .ssh Folder](01-generate-a-key-in-the-ssh-folder.md) has
  passed.
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Check the test key's names are free

Check that the test key's names are free. This stops with an error if a file of
that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-dc"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    "$key is free"
}
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`.

> [!WARNING]
>
> If it stopped, run the Cleanup of the test that left the file, usually the
> last test you ran whose Cleanup you did not finish, then run the check again.

```text expected-result __reconstructed__
C:\Users\tester\.ssh\sshepherd-test-dc is free
```

## Procedure

### 1. Generate a key with no --comment

Press Enter without typing at both of `ssh-keygen`'s passphrase prompts. Note
the fingerprint and the comment it prints: steps 2 and 3 compare them.

```powershell shell-windows
sshepherd keys generate sshepherd-test-dc
```

> [!NOTE]
>
> The fingerprint is different for every new key, and your home folder shows
> in place of `C:\Users\tester`. In place of `tester@DESKTOP-TEST01` is
> `ssh-keygen`'s default comment: your user name, `@`, and your computer name.
> The exact form of that default, such as its letter case, comes from Windows'
> `ssh-keygen` and is unverified until a run shows it.

`ssh-keygen` prints these lines first:

```text expected-result __reconstructed__
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tester\.ssh\sshepherd-test-dc
Your public key has been saved in C:\Users\tester\.ssh\sshepherd-test-dc.pub
The key fingerprint is:
SHA256:Zm3Kq8Vt1Xb6Nc4Lw9Pd2Hy7Rs5Gf0Ja3Ue8Ti1Ok6M tester@DESKTOP-TEST01
The key's randomart image is:
```

> [!NOTE]
>
> After the lines above, `ssh-keygen` prints an 11-line randomart picture,
> which is different for every key, and then sshepherd prints the lines below.

These are sshepherd's four lines:

```text expected-result __reconstructed__
created SHA256:Zm3Kq8Vt1Xb6Nc4Lw9Pd2Hy7Rs5Gf0Ja3Ue8Ti1Ok6M tester@DESKTOP-TEST01 (ssh-ed25519)
  private key, keep it secret: C:\Users\tester\.ssh\sshepherd-test-dc
  public key, give it to servers and sites such as GitHub: C:\Users\tester\.ssh\sshepherd-test-dc.pub
  next: run `sshepherd keys add C:\Users\tester\.ssh\sshepherd-test-dc`
```

### 2. Confirm with Windows that the file holds the default comment

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-dc.pub"
```

> [!NOTE]
>
> The fingerprint and the comment below are the ones sshepherd printed in
> step 1.

```text expected-result __reconstructed__
256 SHA256:Zm3Kq8Vt1Xb6Nc4Lw9Pd2Hy7Rs5Gf0Ja3Ue8Ti1Ok6M tester@DESKTOP-TEST01 (ED25519)
```

### 3. Compare the comment with your user and computer name

```powershell shell-windows
"$env:USERNAME@$env:COMPUTERNAME"
```

> [!NOTE]
>
> Your own user and computer name show in place of `tester@DESKTOP-TEST01`.
>
> The output below names the same user and computer as the comment in steps 1
> and 2.

```text expected-result __reconstructed__
tester@DESKTOP-TEST01
```

## Cleanup

Run Cleanup even if an earlier step failed, or you stopped part way.

### C1. Remove the test key from the agent and delete its files

Take the test key out of the agent, in case a failure added it, then delete its
files. Files named `sshepherd-test-…` are only ever made by these tests. If the
agent does not hold the key, `ssh-add` says it could not remove it, which is
fine.

The Windows agent keeps its keys while it is stopped, so the files are deleted
only once the agent is running and no longer holds the key. If the agent is
not running, this stops with a message and deletes nothing.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-dc"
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

### C2. Start the agent, only if C1 stopped

Only if C1 stopped with "the agent is not running", start the agent, then run
C1 again:

```powershell shell-windows
sshepherd start
```

```text expected-result
started the SSH agent at \\.\pipe\openssh-ssh-agent
```

### C3. Confirm the files are gone

Then confirm the files are gone.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-dc", "$HOME\.ssh\sshepherd-test-dc.pub"
```

```text expected-result __reconstructed__
False
False
```

### C4. Next

Go on to [06. Generate An RSA Key At A Full Path](06-generate-an-rsa-key-at-a-full-path.md).
