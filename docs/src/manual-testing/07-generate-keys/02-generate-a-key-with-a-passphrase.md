# 02. Generate A Key With A Passphrase

## Purpose

This test checks that the passphrase you type at `ssh-keygen`'s prompts, when
`sshepherd keys generate` runs it, protects the new private key. It passes when
sshepherd prints its four lines, the private key cannot be read without the
passphrase, and can be read with it.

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
    $key = "$HOME\.ssh\sshepherd-test-p"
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
C:\Users\tester\.ssh\sshepherd-test-p is free
```

## Procedure

### 1. Generate the key with a passphrase

Choose a passphrase you will remember for the next steps. Type it at
`ssh-keygen`'s first prompt, and the same again at its second.

```powershell shell-windows
sshepherd keys generate sshepherd-test-p --comment "sshepherd test p"
```

> [!NOTE]
>
> The fingerprint after `SHA256:` is different for every new key, and your
> home folder shows in place of `C:\Users\tester`.
>
> What you type at the two passphrase prompts does not show.

`ssh-keygen` prints these lines first:

```text expected-result __reconstructed__
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tester\.ssh\sshepherd-test-p
Your public key has been saved in C:\Users\tester\.ssh\sshepherd-test-p.pub
The key fingerprint is:
SHA256:Tm5wQ8zLk2Nc7Vb1Xr4Yh9Pd3Js6Fa0Gu8Ei2Ko5RqW sshepherd test p
The key's randomart image is:
```

> [!NOTE]
>
> After the lines above, `ssh-keygen` prints an 11-line randomart picture,
> which is different for every key, and then sshepherd prints the lines below.

These are sshepherd's four lines:

```text expected-result __reconstructed__
created SHA256:Tm5wQ8zLk2Nc7Vb1Xr4Yh9Pd3Js6Fa0Gu8Ei2Ko5RqW sshepherd test p (ssh-ed25519)
  private key, keep it secret: C:\Users\tester\.ssh\sshepherd-test-p
  public key, give it to servers and sites such as GitHub: C:\Users\tester\.ssh\sshepherd-test-p.pub
  next: run `sshepherd keys add C:\Users\tester\.ssh\sshepherd-test-p`
```

### 2. Check the private key cannot be read without the passphrase

Ask Windows' `ssh-keygen` to read the private key with an empty passphrase.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -y -P '' -f "$HOME\.ssh\sshepherd-test-p"
```

> [!NOTE]
>
> Your home folder shows in place of `C:\Users\tester`. No key is printed.

```text expected-result __reconstructed__
Load key "C:\Users\tester\.ssh\sshepherd-test-p": incorrect passphrase supplied to decrypt private key
```

### 3. Check the private key can be read with the passphrase

`ssh-keygen` asks `Enter passphrase:`. Type the passphrase from step 1 there,
and press Enter. Note the key it prints: the next part of this step compares
it with the public key file.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -y -f "$HOME\.ssh\sshepherd-test-p"
```

> [!NOTE]
>
> The text after `ssh-ed25519 ` is different for every key. What you type at
> the prompt does not show.

```text expected-result __reconstructed__
Enter passphrase:
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIK7xQm2Lw9Rz4Nb6Vt1Hc8Ys3Jd5Fp0Ga7Ue2Ti9Ok4P sshepherd test p
```

Then show the public key file. Its first two fields, `ssh-ed25519` and the
text after it, are the same as in the key the command above printed.

```powershell shell-windows
Get-Content "$HOME\.ssh\sshepherd-test-p.pub"
```

> [!NOTE]
>
> Your key's text shows in place of the one below.

```text expected-result __reconstructed__
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIK7xQm2Lw9Rz4Nb6Vt1Hc8Ys3Jd5Fp0Ga7Ue2Ti9Ok4P sshepherd test p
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
    $key = "$HOME\.ssh\sshepherd-test-p"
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
Test-Path "$HOME\.ssh\sshepherd-test-p", "$HOME\.ssh\sshepherd-test-p.pub"
```

```text expected-result __reconstructed__
False
False
```

### C4. Next

Go on to [03. Generate An ECDSA Key](03-generate-an-ecdsa-key.md).
