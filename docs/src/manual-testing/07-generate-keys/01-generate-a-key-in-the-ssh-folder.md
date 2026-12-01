# 01. Generate A Key In The .ssh Folder

## Purpose

This test checks that `sshepherd keys generate` with a plain name and a
`--comment` makes an Ed25519 key pair in your `.ssh` folder, says the new key,
both file paths, which one to keep secret and which to give to servers, and the
command that adds it, and does not add it to the agent. It passes when the four
lines match, Windows' `ssh-keygen` reads the same key from the file, the
private key has the permissions `ssh` requires, and the agent holds what it
held before.

## Platforms

All.

## Prerequisites

- Everything in [Before You Start](../README.md#before-you-start).
- Everything in this feature's
  [Shared Prerequisites](README.md#shared-prerequisites).
- An ordinary console. No elevated rights are needed.

## Setup

### S1. Record the keys the agent holds

Record the keys the agent holds now, so you can check the new key is not added.
Keep this output.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each key the agent holds, or `The agent has no identities.`

### S2. Check the test key's names are free

Check that the test key's names are free. This stops with an error if a file of
that name is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-g"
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
C:\Users\tester\.ssh\sshepherd-test-g is free
```

## Procedure

### 1. Generate the key

Press Enter without typing at both of `ssh-keygen`'s passphrase prompts, so the
key has no passphrase. Note the fingerprint it prints: the steps below show it
in place of `Rk2vT8mQx4LcW9pZb7nJ3sYhF6dA1uGe0oKiNqVwXyE`.

```powershell shell-windows
sshepherd keys generate sshepherd-test-g --comment "sshepherd test g"
```

> [!NOTE]
>
> The fingerprint after `SHA256:` is different for every new key, and your
> home folder shows in place of `C:\Users\tester`.

`ssh-keygen` prints these lines first:

```text expected-result __reconstructed__
Generating public/private ed25519 key pair.
Enter passphrase (empty for no passphrase):
Enter same passphrase again:
Your identification has been saved in C:\Users\tester\.ssh\sshepherd-test-g
Your public key has been saved in C:\Users\tester\.ssh\sshepherd-test-g.pub
The key fingerprint is:
SHA256:Rk2vT8mQx4LcW9pZb7nJ3sYhF6dA1uGe0oKiNqVwXyE sshepherd test g
The key's randomart image is:
```

> [!NOTE]
>
> After the lines above, `ssh-keygen` prints an 11-line randomart picture,
> which is different for every key, and then sshepherd prints the lines below.
>
> The fingerprint in the `created` line below matches the one `ssh-keygen`
> printed above.

These are sshepherd's four lines:

```text expected-result __reconstructed__
created SHA256:Rk2vT8mQx4LcW9pZb7nJ3sYhF6dA1uGe0oKiNqVwXyE sshepherd test g (ssh-ed25519)
  private key, keep it secret: C:\Users\tester\.ssh\sshepherd-test-g
  public key, give it to servers and sites such as GitHub: C:\Users\tester\.ssh\sshepherd-test-g.pub
  next: run `sshepherd keys add C:\Users\tester\.ssh\sshepherd-test-g`
```

### 2. Confirm with Windows that the file holds that key

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$HOME\.ssh\sshepherd-test-g.pub"
```

> [!NOTE]
>
> The fingerprint below is the one sshepherd printed in step 1.

```text expected-result __reconstructed__
256 SHA256:Rk2vT8mQx4LcW9pZb7nJ3sYhF6dA1uGe0oKiNqVwXyE sshepherd test g (ED25519)
```

### 3. Confirm the private key's permissions

```powershell shell-windows
icacls "$HOME\.ssh\sshepherd-test-g"
```

> [!NOTE]
>
> Your own account shows in place of `DESKTOP-TEST01\tester`, and your home
> folder in place of `C:\Users\tester`.
>
> Only the three entries below are listed. No other user or group, such as
> `Users` or `Everyone`, has access.

```text expected-result __reconstructed__
C:\Users\tester\.ssh\sshepherd-test-g DESKTOP-TEST01\tester:(F)
                                      NT AUTHORITY\SYSTEM:(F)
                                      BUILTIN\Administrators:(F)

Successfully processed 1 files; Failed processing 0 files
```

### 4. Check keys list shows the key not in the agent

`2>$null` hides any note `keys list` adds on standard error, such as the one it
gives when the agent holds no keys, so only the test key's row shows.

```powershell shell-windows
sshepherd keys list 2>$null | Select-String 'sshepherd-test-g'
```

> [!NOTE]
>
> Your home folder and fingerprint show in place of the ones below.

```text expected-result __reconstructed__
not in agent  SHA256:Rk2vT8mQx4LcW9pZb7nJ3sYhF6dA1uGe0oKiNqVwXyE sshepherd test g (ssh-ed25519)  C:\Users\tester\.ssh\sshepherd-test-g
```

### 5. Confirm with Windows that the key was not added

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines Setup recorded. `sshepherd test g` is not among them.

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
Test-Path "$HOME\.ssh\sshepherd-test-g", "$HOME\.ssh\sshepherd-test-g.pub"
```

```text expected-result __reconstructed__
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
> The same lines Setup recorded.

### C5. Next

Go on to [02. Generate A Key With A Passphrase](02-generate-a-key-with-a-passphrase.md).
