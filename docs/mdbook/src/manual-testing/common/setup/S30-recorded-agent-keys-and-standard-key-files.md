# S30. Recorded Agent Keys And Standard Key Files Setup

> [!PURPOSE]
>
> Lists your own standard key files, and records the keys the agent holds in a file the teardown reads.
>
> It uses your own standard key files, and never changes or deletes them.

### 1. Let this console run the build as sshepherd

> [!WHY]
>
> The test types `sshepherd`, which a new console does not know.

> [!NOTE]
>
> Run this at the root of the sshepherd repository, the folder you built in [00. Before You Start](../../00-before-you-start/00-before-you-start.md).

```powershell shell-windows
Set-Alias sshepherd (Resolve-Path .\target\release\sshepherd.exe)
```

> [!WARNING]
>
> If it prints an error, this console is not at the root of the repository: change to it, then run this step again.

```text expected-result __unverified__
```

### 2. List the standard key files you have

> [!WHY]
>
> The test gives one result for each standard private key file, in the order this lists them.

> [!IMPORTANT]
>
> You need at least one of your own standard key files, `id_ed25519`, `id_ecdsa` or `id_rsa`, in your `.ssh` folder, each with its `.pub` beside it: without a `.pub`, sshepherd cannot tell whether the agent already holds the key, so the test's results do not apply.
>
> You need the passphrases of your own standard keys, if they have them.

> [!NOTE]
>
> This changes nothing.
>
> It lists only names from `id_ed25519`, `id_ed25519.pub`, `id_ecdsa`, `id_ecdsa.pub`, `id_rsa` and `id_rsa.pub`; other files, such as `id_rsa_github`, are not listed.

```powershell shell-windows
Get-ChildItem "$HOME\.ssh\*" -Include id_ed25519, id_ed25519.pub, id_ecdsa, id_ecdsa.pub, id_rsa, id_rsa.pub | Select-Object Name
```

> [!WARNING]
>
> If it listed no private key file, or a private key file without its `.pub`, stop here and skip this test: go on to [10. Refuse When There Are No Standard Key Files](../../08-add-keys/10-refuse-when-there-are-no-standard-key-files.md), which covers having none.

> [!EXPECTED]
>
> A table headed `Name`, with a line for each of those files you have: for someone whose only standard key is `id_ed25519`, the two lines `id_ed25519` and `id_ed25519.pub`.
>
> Keep this output: steps 1 and 2 of the test give one result for each private key file it lists, in the order `id_ed25519`, `id_ecdsa`, `id_rsa`.

### 3. Record the keys the agent holds

> [!WHY]
>
> The test can add your standard keys to the agent, and the teardown takes out only the ones this record does not hold.

> [!NOTE]
>
> This stops with an error, and records nothing, if a record from an earlier run is still there.

```powershell shell-windows
& {
    $record = "$env:TEMP\sshepherd-test-standard-keys.txt"
    if (Test-Path $record) { throw "$record is left from an earlier run; run this test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l | Set-Content $record
    Get-Content $record
}
```

> [!WARNING]
>
> If it stopped because `sshepherd-test-standard-keys.txt` is there, run the [T25. Recorded Agent Keys And Standard Key Files Teardown](../teardown/T25-recorded-agent-keys-and-standard-key-files.md), then start this setup again.

> [!EXPECTED]
>
> One line for each key the agent holds, or `The agent has no identities.`
>
> Keep this output: it is checked against later.
