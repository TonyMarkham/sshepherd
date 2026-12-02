# Default Agent Teardown

> [!PURPOSE]
>
> Gets `SSH_AUTH_SOCK` back after the setup took it out of the console, and checks that it matches what the setup recorded.

### 1. Close the test console

> [!WHY]
>
> Step 4 of the setup removed `SSH_AUTH_SOCK` from this console only, and only a new console gets it back.

> [!EXPECTED]
>
> The console window closes.

### 2. Check SSH_AUTH_SOCK in a new console

> [!WHY]
>
> This checks that `SSH_AUTH_SOCK` is back to what step 3 of the setup recorded.

> [!NOTE]
>
> Open a new PowerShell 7 console, not one opened with **Run as administrator**, and run this there.
>
> This is now your test console, so give it the `sshepherd` alias again, as step 2 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md) does.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

If step 3 of the setup printed nothing:

```text expected-result __unverified__
```

If step 3 of the setup printed a path:

> [!EXPECTED]
>
> The same path.
