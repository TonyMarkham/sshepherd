# 06. Keep The File's Access List

> [!PURPOSE]
>
> `sshepherd config`, adding its block to a `~/.ssh/config` whose access list was narrowed, keeps that access list, so `ssh` still reads the file.

> [!SETUP]
>
> [S65. Test SSH Config With A Narrowed Access List](../common/setup/S65-test-ssh-config-with-a-narrowed-access-list.md)

### 1. Point ssh in this console at another pipe

> [!WHY]
>
> Nothing serves this pipe, so `ssh` in this console will not find the Windows agent, and `config` has a block to add.

```powershell shell-windows
$env:SSH_AUTH_SOCK = '\\.\pipe\sshepherd-test-nothing'
```

```text expected-result __unverified__
```

### 2. Note the test file's access list

> [!WHY]
>
> Step 4 compares the access list after `config` with this one.

```powershell shell-windows
$access = & { $acl = Get-Acl "$HOME\.ssh\config"; "protected $($acl.AreAccessRulesProtected)"; $acl.Access | ForEach-Object { "$($_.IdentityReference) $($_.AccessControlType) $($_.FileSystemRights) inherited $($_.IsInherited)" } }
$access
```

> [!EXPECTED]
>
> Three lines.
>
> The first is `protected True`.
>
> The other two, in either order, are your account's name, such as your computer's or domain's name, a backslash and your user name, followed by ` Allow FullControl inherited False`, and `NT AUTHORITY\SYSTEM Allow FullControl inherited False`.

### 3. Add the block

> [!WHY]
>
> `config` writes the new contents beside the file, then puts them in its place, which is where the access list could change.

```powershell shell-windows
sshepherd config
```

> [!EXPECTED]
>
> Five lines.
>
> The first is the full path of your `~/.ssh/config`, such as `C:\Users\` followed by your user name and `\.ssh\config`, then ` gets this block:`.
>
> The next three are indented by two spaces: `# sshepherd: start of managed block`, `IdentityAgent //./pipe/openssh-ssh-agent` and `# sshepherd: end of managed block`.
>
> The last is `added the sshepherd block to ` followed by the same path as the first line.

### 4. Check the access list is unchanged

> [!WHY]
>
> A file that takes the place of `~/.ssh/config` must not change who may read or change it.

> [!NOTE]
>
> Run this in the same console as step 2, which keeps that step's list in `$access`.

```powershell shell-windows
$after = & { $acl = Get-Acl "$HOME\.ssh\config"; "protected $($acl.AreAccessRulesProtected)"; $acl.Access | ForEach-Object { "$($_.IdentityReference) $($_.AccessControlType) $($_.FileSystemRights) inherited $($_.IsInherited)" } }
($after -join '|') -eq ($access -join '|')
```

```text expected-result __unverified__
True
```

### 5. Check ssh still reads the file

> [!WHY]
>
> `ssh` refuses a configuration file whose access list lets others change it, so this checks it reads the file `config` wrote, block included.

```powershell shell-windows
& "$env:SystemRoot\System32\OpenSSH\ssh.exe" -G sshepherd.invalid | Select-String '^identityagent'
```

```text expected-result __unverified__
identityagent //./pipe/openssh-ssh-agent
```

> [!TEARDOWN]
>
> [T56. Test SSH Config](../common/teardown/T56-test-ssh-config.md)

> [!NEXT]
>
> [17. Env](../17-env/README.md)
