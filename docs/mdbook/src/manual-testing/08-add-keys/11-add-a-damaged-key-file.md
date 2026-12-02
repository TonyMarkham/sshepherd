# 11. Add A Damaged Key File

> [!PURPOSE]
>
> `sshepherd keys add`, given a key whose `.pub` file is not a public key, refuses with an error that names the file, says what is wrong with it and what to do, and ends with one code location, without running `ssh-add`.

> [!CAUTION]
>
> **Step 1 can't pass yet.**
>
> The rules for every feature in PLAN.md require an error to say what went wrong and what to do, and to end with one code location.
>
> For a damaged `.pub`, `keys add` today prints the message `keys list` uses when it skips a file, which says nothing about what to do, followed by two code locations.
>
> Run step 1 anyway, and the steps after it.
>
> Its box shows what sshepherd prints today, so record step 1 as failed even when your output matches the box.

> [!SETUP]
>
> [S32. Recorded Agent Keys And Damaged Key Pair](../common/setup/S32-recorded-agent-keys-and-damaged-key-pair.md)

### 1. Add the damaged key

> [!WHY]
>
> This checks the error for a key whose `.pub` file is damaged.

> [!CAUTION]
>
> This step can't pass yet.
>
> To pass, it would print one error line on standard error that names the file `sshepherd-test-add-damaged.pub` in your `.ssh` folder by its full path, says the file could not be read as a public key and what to do about it, and ends with exactly one code location in square brackets.
>
> The definition of `keys add` gives no wording for this case.
>
> Today sshepherd prints the message `keys list` uses when it skips a file, which makes no sense for an add, followed by two code locations.
>
> Run it anyway, and go on to the steps after it.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-add-damaged"
```

> [!NOTE]
>
> This is what sshepherd prints today, not what the definition requires.
>
> No passphrase is asked for, and there is no `ssh-add` output.

> [!EXPECTED]
>
> One line on standard error: `skipped`, the path of `sshepherd-test-add-damaged.pub` in your `.ssh` folder, `: it is not an OpenSSH public key file`, and two code locations in square brackets.

### 2. Check the error is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the error should not show.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-add-damaged" 2>$null
```

```text expected-result __unverified__
```

### 3. Confirm with Windows that the agent's keys are unchanged

> [!WHY]
>
> This checks the refusal left the agent alone.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> The same lines step 2 of the setup recorded.

> [!TEARDOWN]
>
> [T27. Recorded Agent Keys And Damaged Key Pair](../common/teardown/T27-recorded-agent-keys-and-damaged-key-pair.md)

> [!NEXT]
>
> [12. Add Refuses Without A Terminal](12-add-refuses-without-a-terminal.md)
