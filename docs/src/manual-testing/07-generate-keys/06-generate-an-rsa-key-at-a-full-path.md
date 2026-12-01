# 06. Generate An RSA Key At A Full Path

## Purpose

This test checks that `sshepherd keys generate`, given a full path rather than
a plain name, writes the key pair exactly at that path, not in your `.ssh`
folder. It passes `--type rsa` and a `--comment` too, but checks only where
the files go and that they hold the key sshepherd reports. It passes when the
four lines name the path given, the files are there and not in `.ssh`, and
Windows' `ssh-keygen` reads the key from the file at that path.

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

Check that the test key's names are free, both in your temporary folder, where
the key goes, and in `.ssh`, where it must not go. This stops with an error if
any of those files is already there.

```powershell shell-windows
& {
    foreach ($key in "$env:TEMP\sshepherd-test-r", "$HOME\.ssh\sshepherd-test-r") {
        if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's Cleanup first" }
    }
    "$env:TEMP\sshepherd-test-r is free"
}
```

> [!NOTE]
>
> Your temporary folder shows in place of `C:\Users\tester\AppData\Local\Temp`.

> [!WARNING]
>
> If it stopped, run the Cleanup of the test that left the file, usually the
> last test you ran whose Cleanup you did not finish, then run the check again.

```text expected-result __reconstructed__
C:\Users\tester\AppData\Local\Temp\sshepherd-test-r is free
```

## Procedure

### 1. Generate an RSA key at a full path

Press Enter without typing at both of `ssh-keygen`'s passphrase prompts. Making
an RSA key can take a few seconds, before the first prompt appears. Note the fingerprint
it prints: step 3 shows it in place of
`Vb3Nm8Qw1Ez6Rt4Yu9Io2Pa7Sd5Fg0Hj3Kl8Zx1Cv6B`.

```powershell shell-windows
sshepherd keys generate "$env:TEMP\sshepherd-test-r" --type rsa --comment "sshepherd test r"
```

> [!NOTE]
>
> The fingerprint is different for every new key, and your temporary folder
> shows in place of `C:\Users\tester\AppData\Local\Temp`.

`ssh-keygen` prints these lines first:

```text expected-result __reconstructed__
Generating public/private rsa key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tester\AppData\Local\Temp\sshepherd-test-r
Your public key has been saved in C:\Users\tester\AppData\Local\Temp\sshepherd-test-r.pub
The key fingerprint is:
SHA256:Vb3Nm8Qw1Ez6Rt4Yu9Io2Pa7Sd5Fg0Hj3Kl8Zx1Cv6B sshepherd test r
The key's randomart image is:
```

> [!NOTE]
>
> After the lines above, `ssh-keygen` prints an 11-line randomart picture,
> which is different for every key, and then sshepherd prints the lines below.
>
> Both paths in the lines below are in your temporary folder, exactly where the
> command named, and neither is in `.ssh`.

These are sshepherd's four lines:

```text expected-result __reconstructed__
created SHA256:Vb3Nm8Qw1Ez6Rt4Yu9Io2Pa7Sd5Fg0Hj3Kl8Zx1Cv6B sshepherd test r (ssh-rsa)
  private key, keep it secret: C:\Users\tester\AppData\Local\Temp\sshepherd-test-r
  public key, give it to servers and sites such as GitHub: C:\Users\tester\AppData\Local\Temp\sshepherd-test-r.pub
  next: run `sshepherd keys add C:\Users\tester\AppData\Local\Temp\sshepherd-test-r`
```

### 2. Check the files are at the path given and not in .ssh

```powershell shell-windows
Test-Path "$env:TEMP\sshepherd-test-r", "$env:TEMP\sshepherd-test-r.pub", "$HOME\.ssh\sshepherd-test-r", "$HOME\.ssh\sshepherd-test-r.pub"
```

```text expected-result __reconstructed__
True
True
False
False
```

### 3. Confirm with Windows that the file at that path holds the key

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$env:TEMP\sshepherd-test-r.pub"
```

> [!NOTE]
>
> The fingerprint below is the one sshepherd printed in step 1.

```text expected-result __reconstructed__
3072 SHA256:Vb3Nm8Qw1Ez6Rt4Yu9Io2Pa7Sd5Fg0Hj3Kl8Zx1Cv6B sshepherd test r (RSA)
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
    $openssh = "$env:SystemRoot\System32\OpenSSH"
    foreach ($key in "$env:TEMP\sshepherd-test-r", "$HOME\.ssh\sshepherd-test-r") {
        if (Test-Path "$key.pub") {
            if ((Get-Service ssh-agent).Status -ne 'Running') { throw "the agent is not running, so the test key can't be removed from it; run ``sshepherd start``, then this block again" }
            & "$openssh\ssh-add.exe" -d "$key.pub"
            $fingerprint = (& "$openssh\ssh-keygen.exe" -lf "$key.pub").Split(' ')[1]
            if ((& "$openssh\ssh-add.exe" -l) -match [regex]::Escape($fingerprint)) { throw "the agent still holds $fingerprint, so the key files were kept" }
        }
        Remove-Item $key, "$key.pub" -ErrorAction SilentlyContinue
    }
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
Test-Path "$env:TEMP\sshepherd-test-r", "$env:TEMP\sshepherd-test-r.pub", "$HOME\.ssh\sshepherd-test-r", "$HOME\.ssh\sshepherd-test-r.pub"
```

```text expected-result __reconstructed__
False
False
False
False
```

### C4. Next

Go on to [07. Generate Without A Running Agent](07-generate-without-a-running-agent.md).
