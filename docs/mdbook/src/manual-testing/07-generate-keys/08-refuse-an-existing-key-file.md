# 08. Refuse An Existing Key File

> [!PURPOSE]
>
> `sshepherd keys generate` refuses a name whose key files already exist, before `ssh-keygen` asks anything, so no file is ever written over.

> [!SETUP]
>
> [S19. Key X And Its Hashes](../common/setup/S19-key-x-and-its-hashes.md)

### 1. Try to generate a key with the same name

> [!WHY]
>
> This checks that an existing key's name is refused, with no `ssh-keygen` prompt or message before the error.

> [!CAUTION]
>
> If `ssh-keygen` runs anyway, it asks whether to write over the existing file, ending `Overwrite (y/n)?`, and this step failed.
>
> Type `n` and press Enter, so the test key is not written over, then note the failure and go on to the next step.

```powershell shell-windows
sshepherd keys generate sshepherd-test-x
```

> [!EXPECTED]
>
> One line: the path of `sshepherd-test-x` in your `.ssh` folder, then ``already exists, so no key was made; give the new key another name, such as `github` ``, and one code location in square brackets.

### 2. Check the error is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the error from step 1 should not show.

> [!CAUTION]
>
> If `ssh-keygen` runs anyway and asks `Overwrite (y/n)?`, this step failed.
>
> Type `n` and press Enter, so the test key is not written over, then note the failure and go on to the next step.

```powershell shell-windows
sshepherd keys generate sshepherd-test-x 2>$null
```

```text expected-result __unverified__
```

### 3. Check the refusal comes before the terminal check

> [!WHY]
>
> With no terminal, the existing file is still what is refused, rather than the missing terminal.

```powershell shell-windows
"" | sshepherd keys generate sshepherd-test-x
```

> [!WARNING]
>
> If it prints `keys generate needs a terminal to ask for a passphrase` instead, this step failed: note it, and go on to the next step.

> [!EXPECTED]
>
> One line: the path of `sshepherd-test-x` in your `.ssh` folder, then ``already exists, so no key was made; give the new key another name, such as `github` ``, and one code location in square brackets.

### 4. Check both files are unchanged

> [!WHY]
>
> This checks that nothing wrote over the existing key.

```powershell shell-windows
Get-FileHash "$HOME\.ssh\sshepherd-test-x", "$HOME\.ssh\sshepherd-test-x.pub" | Select-Object Hash, Path
```

> [!EXPECTED]
>
> The same two hashes and paths step 2 of the setup printed.

> [!TEARDOWN]
>
> [T16. Key X And Its Hashes](../common/teardown/T16-key-x-and-its-hashes.md)

> [!NEXT]
>
> [09. Refuse A Public Key Name](09-refuse-a-public-key-name.md)
