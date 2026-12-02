# Recorded Agent Keys And Damaged Key Pair Teardown

> [!PURPOSE]
>
> Deletes the damaged key pair the setup made, and checks it is gone.
>
> Run it even if a step of the test failed, or you stopped part way.

### 1. Delete the damaged files

> [!WHY]
>
> This deletes what step 5 of the setup made; nothing was added to the agent.

> [!NOTE]
>
> Run this in your test console.
>
> Files named `sshepherd-test-…` are only ever made by these tests.

```powershell shell-windows
Remove-Item "$HOME\.ssh\sshepherd-test-add-damaged", "$HOME\.ssh\sshepherd-test-add-damaged.pub" -ErrorAction SilentlyContinue
```

```text expected-result __unverified__
```

### 2. Confirm the damaged files are gone

> [!WHY]
>
> This checks that step 1 deleted both files.

```powershell shell-windows
Test-Path "$HOME\.ssh\sshepherd-test-add-damaged", "$HOME\.ssh\sshepherd-test-add-damaged.pub"
```

```text expected-result __unverified__
False
False
```
