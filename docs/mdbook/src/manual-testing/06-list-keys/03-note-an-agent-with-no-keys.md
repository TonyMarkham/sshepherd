# 03. Note An Agent With No Keys

> [!PURPOSE]
>
> `sshepherd keys list`, when the agent is running and holds no keys but key files exist, still lists the files and adds a note on standard error that the agent lists no keys.

> [!SETUP]
>
> [S09. Empty Agent And Key N](../common/setup/S09-empty-agent-and-key-n.md)

### 1. Confirm with Windows that the agent holds no keys

> [!WHY]
>
> This checks the agent is empty before `keys list` reports on it.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result __unverified__
The agent has no identities.
```

### 2. List the keys

> [!WHY]
>
> This checks that the files are still listed, every one `not in agent`, with the note after them.

```powershell shell-windows
sshepherd keys list
```

> [!NOTE]
>
> The note's wording comes from the definition of `keys list`, which names a locked agent as the reason one may list no keys.
>
> The Windows agent cannot be locked at all, which [01. Lock Is Unsupported](../11-lock-and-unlock/01-lock-is-unsupported.md) checks later in this book, so on Windows the note's second half does not apply.
>
> `PLAN.md` and `PLAN_win.md` give this wording as it is; whether Windows should word it differently is question 5 in [MANUAL_TEST_win.md](https://github.com/TonyMarkham/sshepherd/blob/main/MANUAL_TEST_win.md#problems-this-test-already-knows-about), and this test checks the wording the code prints today.

> [!EXPECTED]
>
> A row starting `not in agent` for each of your own `.pub` files in `.ssh`, sorted by path with the test key's row.
>
> The test key's row: `not in agent`, two spaces, the fingerprint step 3 of the setup printed, `sshepherd test n (ssh-ed25519)`, two spaces, and the path of `sshepherd-test-n` in your `.ssh` folder.
>
> After all the rows, with no code location after it, because it is a note, not an error: ``note: the SSH agent lists no keys; if it's locked, `sshepherd keys unlock` unlocks it``

### 3. Check the note is on standard error

> [!WHY]
>
> `2>$null` hides what goes to standard error, so the `note:` line should not show.

```powershell shell-windows
sshepherd keys list 2>$null
```

> [!EXPECTED]
>
> The same rows as step 2, the test key's row among them, and no `note:` line.

> [!TEARDOWN]
>
> [T06. Empty Agent And Key N](../common/teardown/T06-empty-agent-and-key-n.md)

> [!NEXT]
>
> [04. List Keys With A Stopped Agent](04-list-keys-with-a-stopped-agent.md)
