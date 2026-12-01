# 03. Generate An ECDSA Key

## Purpose

This test checks that `sshepherd keys generate` with `--type ecdsa` makes an
ECDSA key, rather than the default Ed25519, and shows its type as
`ecdsa-sha2-nistp256`. It passes when the first line names that type, and
Windows' `ssh-keygen` reads an ECDSA key from the file.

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
    $key = "$HOME\.ssh\sshepherd-test-e"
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
C:\Users\tester\.ssh\sshepherd-test-e is free
```

## Procedure

### 1. Generate an ECDSA key

Press Enter without typing at both of `ssh-keygen`'s passphrase prompts. Note
the fingerprint it prints: step 2 shows it in place of
`Hc5Wy1Pq8Ks3Ng7Lb0Xv4Tz9Md2Ja6Rf/Ue+Ok1Si3Q`.

```powershell shell-windows
sshepherd keys generate sshepherd-test-e --type ecdsa --comment "sshepherd test e"
```

> [!NOTE]
>
> The fingerprint is different for every new key, and your home folder shows
> in place of `C:\Users\tester`.

`ssh-keygen` prints these lines first:

```text expected-result __reconstructed__
Generating public/private ecdsa key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tester\.ssh\sshepherd-test-e
Your public key has been saved in C:\Users\tester\.ssh\sshepherd-test-e.pub
The key fingerprint is:
SHA256:Hc5Wy1Pq8Ks3Ng7Lb0Xv4Tz9Md2Ja6Rf/Ue+Ok1Si3Q sshepherd test e
The key's randomart image is:
```

> [!NOTE]
>
> After the lines above, `ssh-keygen` prints an 11-line randomart picture,
> which is different for every key, and then sshepherd prints the lines below.
>
> The type in brackets at the end of the first line below is
> `(ecdsa-sha2-nistp256)`, not `(ssh-ed25519)`.

These are sshepherd's four lines:

```text expected-result __reconstructed__
created SHA256:Hc5Wy1Pq8Ks3Ng7Lb0Xv4Tz9Md2Ja6Rf/Ue+Ok1Si3Q sshepherd test e (ecdsa-sha2-nistp256)
  private key, keep it secret: C:\Users\tester\.ssh\sshepherd-test-e
  public key, give it to servers and sites such as GitHub: C:\Users\tester\.ssh\sshepherd-test-e.pub
  next: run `sshepherd keys add C:\Users\tester\.ssh\sshepherd-test-e`
```

### 2. Confirm with Windows that the file holds an ECDSA key

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-e.pub"
```

> [!NOTE]
>
> The fingerprint below is the one sshepherd printed in step 1, and the type is
> `(ECDSA)`.

```text expected-result __reconstructed__
256 SHA256:Hc5Wy1Pq8Ks3Ng7Lb0Xv4Tz9Md2Ja6Rf/Ue+Ok1Si3Q sshepherd test e (ECDSA)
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
    $key = "$HOME\.ssh\sshepherd-test-e"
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
Test-Path "$HOME\.ssh\sshepherd-test-e", "$HOME\.ssh\sshepherd-test-e.pub"
```

```text expected-result __reconstructed__
False
False
```

### C4. Next

Go on to [04. Generate A Key With An Empty Comment](04-generate-a-key-with-an-empty-comment.md).
