# 06. Remove Refuses A Key With All

> [!PURPOSE]
>
> `sshepherd keys remove` refuses a key given together with `--all`, as an argument error, rather than guessing which was meant.

> [!SETUP]
>
> [S43. Recorded Agent Keys And Added Key RC](../common/setup/S43-recorded-agent-keys-and-added-key-rc.md)

### 1. Run remove with a key and `--all`

> [!WHY]
>
> This checks the two are refused together.

> [!CAUTION]
>
> If `sshepherd` wrongly removes every key here, your own keys leave the agent too, and on Windows they do not come back when it restarts.
>
> The teardown adds them back from the private key files the setup recorded.

```powershell shell-windows
sshepherd keys remove "$HOME\.ssh\sshepherd-test-rc" --all
```

> [!NOTE]
>
> This is clap's own usage error, so it has no code location.
>
> `Usage:` names `sshepherd.exe`, the program the alias runs.

```text expected-result __unverified__
error: the argument '[KEY]' cannot be used with '--all'

Usage: sshepherd.exe keys remove <KEY>

For more information, try '--help'.
```

### 2. Check the error is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the error should not show.

```powershell shell-windows
sshepherd keys remove "$HOME\.ssh\sshepherd-test-rc" --all 2>$null
```

```text expected-result __unverified__
```

### 3. Confirm with Windows that nothing was removed

> [!WHY]
>
> This checks neither the named key nor any other was removed.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each fingerprint step 3 of the setup printed, plus one ending `sshepherd test rc (ED25519)`.
>
> If the setup printed `The agent has no identities.`, the test key's line is the only output.

> [!TEARDOWN]
>
> [T38. Recorded Agent Keys And Added Key RC](../common/teardown/T38-recorded-agent-keys-and-added-key-rc.md)

> [!NEXT]
>
> [07. A Removal Survives A Restart](07-removal-survives-a-restart.md)
