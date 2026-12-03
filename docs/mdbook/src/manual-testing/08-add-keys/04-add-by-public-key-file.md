# 04. Add By Public Key File

> [!PURPOSE]
>
> `sshepherd keys add`, given a key's `.pub` file, adds the private key beside it to the agent.

> [!SETUP]
>
> [S25. Recorded Agent Keys And Key U](../common/setup/S25-recorded-agent-keys-and-key-u.md)

### 1. Add the key by its public key file

> [!WHY]
>
> This checks that `keys add` hands `ssh-add` the private key beside the `.pub` named.

```powershell shell-windows
sshepherd keys add "$HOME\.ssh\sshepherd-test-u.pub"
```

> [!NOTE]
>
> `ssh-add`'s line names `sshepherd-test-u`, without `.pub`: sshepherd handed it the private key beside the file you named.
>
> The key has no passphrase, so no passphrase is asked for.

```text expected-result
Identity added: C:\Users\tony\.ssh\sshepherd-test-u (sshepherd test u)
added SHA256:Lhv+FG3/vx2CAsAmaYykKOQSbn5vidWCrEHdRbhvmiA sshepherd test u (ssh-ed25519); the agent keeps it until `sshepherd keys remove` removes it
```

### 2. Confirm with Windows that the agent holds the key

> [!WHY]
>
> This checks the agent itself now holds the key.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh-add.exe" -l
```

```text expected-result
256 SHA256:Lhv+FG3/vx2CAsAmaYykKOQSbn5vidWCrEHdRbhvmiA sshepherd test u (ED25519)
```

> [!TEARDOWN]
>
> [T22. Recorded Agent Keys And Key U](../common/teardown/T22-recorded-agent-keys-and-key-u.md)

> [!NEXT]
>
> [05. Add Ignores SSH_AUTH_SOCK](05-add-ignores-ssh-auth-sock.md)
