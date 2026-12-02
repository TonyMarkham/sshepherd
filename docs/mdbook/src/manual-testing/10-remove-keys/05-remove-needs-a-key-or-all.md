# 05. Remove Needs A Key Or All

> [!PURPOSE]
>
> Leaving out the key in `sshepherd keys remove`, without `--all`, never removes everything: it is an argument error that says a key is needed.

> [!SETUP]
>
> [S42. Recorded Agent Keys And Added Key RR](../common/setup/S42-recorded-agent-keys-and-added-key-rr.md)

### 1. Run remove with no key

> [!WHY]
>
> This checks a missing key is refused rather than taken to mean every key.

> [!CAUTION]
>
> If `sshepherd` wrongly removes every key here, your own keys leave the agent too, and on Windows they do not come back when it restarts.
>
> The teardown adds them back from the private key files the setup recorded.

```powershell shell-windows
sshepherd keys remove
```

> [!NOTE]
>
> This is clap's own usage error, so it has no code location.
>
> `Usage:` names `sshepherd.exe`, the program the alias runs.

```text expected-result __unverified__
error: the following required arguments were not provided:
  <KEY>

Usage: sshepherd.exe keys remove <KEY>

For more information, try '--help'.
```

### 2. Check the error is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the error should not show.

```powershell shell-windows
sshepherd keys remove 2>$null
```

```text expected-result __unverified__
```

### 3. Confirm with Windows that nothing was removed

> [!WHY]
>
> This checks the refusal left every key in the agent.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

> [!EXPECTED]
>
> One line for each fingerprint step 3 of the setup printed, plus one ending `sshepherd test rr (ED25519)`.
>
> If the setup printed `The agent has no identities.`, the test key's line is the only output.

> [!TEARDOWN]
>
> [T37. Recorded Agent Keys And Added Key RR](../common/teardown/T37-recorded-agent-keys-and-added-key-rr.md)

> [!NEXT]
>
> [06. Remove Refuses A Key With All](06-remove-refuses-a-key-with-all.md)
