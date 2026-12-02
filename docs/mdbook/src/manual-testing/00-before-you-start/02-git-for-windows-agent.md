# 02. Git For Windows Agent

> [!PURPOSE]
>
> [01. Git For Windows Agent In Use](../14-other-agents/01-git-for-windows-agent-in-use.md) and [02. Git For Windows Agent Not In Use](../14-other-agents/02-git-for-windows-agent-not-in-use.md) need Git for Windows, with Git Bash.
>
> If you don't have it, skip this page and those two tests.

### 1. Check you have Git for Windows

> [!WHY]
>
> The Git for Windows tests are optional, and need Git for Windows, with Git Bash.

> [!WARNING]
>
> If you don't have it, skip the rest of this page, and later skip [01. Git For Windows Agent In Use](../14-other-agents/01-git-for-windows-agent-in-use.md) and [02. Git For Windows Agent Not In Use](../14-other-agents/02-git-for-windows-agent-not-in-use.md), which both need it: go on to [03. Pageant](03-pageant.md).

> [!EXPECTED]
>
> You have Git for Windows, with Git Bash.

### 2. Check that a new Git Bash window has no agent

> [!WHY]
>
> The Git for Windows tests start their own Git agent in a new Git Bash window, so a new window must start without one.

> [!NOTE]
>
> Open a new Git Bash window, and run this there.

```bash shell-windows
[ -z "$SSH_AUTH_SOCK" ] && echo "SSH_AUTH_SOCK is not set" || echo "SSH_AUTH_SOCK is already set: open a new Git Bash window"
```

> [!WARNING]
>
> If it says `SSH_AUTH_SOCK is already set`, close the window, open a new one, and check again.

```text expected-result __unverified__
SSH_AUTH_SOCK is not set
```

> [!NEXT]
>
> [03. Pageant](03-pageant.md)
