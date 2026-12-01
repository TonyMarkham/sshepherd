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
> This is now your test console, so give it the `sshepherd` alias again, as step 2 of [01. Prepare To Test](../../01-prepare-to-test/README.md) does.

```powershell shell-windows
$env:SSH_AUTH_SOCK
```

> [!NOTE]
>
> If step 3 of the setup printed a path, this prints the same path instead.

```text expected-result __unverified__
```
