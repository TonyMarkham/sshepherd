# S11. Disabled Stopped Agent And Key LD Setup

> [!PURPOSE]
>
> Makes a test key, then disables the agent and stops it, so a test starts from a stopped, disabled agent with a known key file.

### 1. Let this console run the build as sshepherd

> [!WHY]
>
> The rest of this setup and the test type `sshepherd`, which a new console does not know.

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

### 2. Make the test key

> [!WHY]
>
> `keys list` needs a known key file to list.

> [!NOTE]
>
> This makes `sshepherd-test-ld` in your `.ssh` folder, with no passphrase, using Windows' own `ssh-keygen`.
>
> It stops with an error, and makes nothing, if a file of the test key is already there.

```powershell shell-windows
& {
    $key = "$HOME\.ssh\sshepherd-test-ld"
    if ((Test-Path $key) -or (Test-Path "$key.pub")) { throw "$key is left from an earlier test; run that test's teardown first" }
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -q -t ed25519 -f $key -N '' -C 'sshepherd test ld'
    & "$env:SystemRoot\System32\OpenSSH\ssh-keygen.exe" -lf "$key.pub"
}
```

> [!WARNING]
>
> If it stopped, run the [T08. Disabled Stopped Agent And Key LD Teardown](../teardown/T08-disabled-stopped-agent-and-key-ld.md), which deletes `sshepherd-test-ld`, then start this setup again.

> [!EXPECTED]
>
> One line: `256`, the new key's fingerprint starting `SHA256:`, `sshepherd test ld` and `(ED25519)`.
>
> The fingerprint is different for every new key: note it, because the test looks for it.

### 3. Disable the agent

> [!WHY]
>
> The test needs a disabled agent.

> [!CAUTION]
>
> This step and the next disable the agent and then stop it, so `ssh` and `git` can't use your keys until the teardown starts the agent again.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: do not run the rest of the setup, and go straight to the teardown.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt, so approve it.
>
> ```powershell shell-windows
> sshepherd disable --elevate
> ```
>
> ```text expected-result __unverified__
> disabled the SSH agent; it keeps running until `sshepherd stop` stops it
> ```

### 4. Stop the agent

> [!WHY]
>
> The test starts from a stopped, disabled agent.

> [!WARNING]
>
> If you press **No** at the UAC prompt, sshepherd prints `the administrator prompt was declined`, followed by one code location in square brackets, and changes nothing: do not run the rest of the setup, and go straight to the teardown.

> [!ELEVATED]
>
> > [!NOTE]
> >
> > Run this in your test console: `--elevate` shows a UAC prompt, so approve it.
>
> ```powershell shell-windows
> sshepherd stop --elevate
> ```
>
> ```text expected-result __unverified__
> stopped the SSH agent; its keys are kept, and come back when it starts
> ```
