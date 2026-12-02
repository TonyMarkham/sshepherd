# Fix: The sshepherd Alias In New Consoles

## Book

`docs/mdbook`, the book whose `book.toml` is `docs/mdbook/book.toml`. Not the legacy book in `docs/`.

Every path below is relative to `docs/mdbook/src/manual-testing/`.

## The problem

`sshepherd` is a PowerShell alias, set by step 2 of `00-before-you-start/00-before-you-start.md`:

```powershell
Set-Alias sshepherd (Resolve-Path .\target\release\sshepherd.exe)
```

It lasts only as long as the console, and `Resolve-Path` only finds the build from the root of the repository.

Six docs have the tester open a new console that a later step or test runs `sshepherd` in, and none of them has a step that sets the alias.
Opening the console, changing to the root of the repository and setting the alias are all buried in a `[!NOTE]`, as one sentence pointing back at `00. Before You Start`:

> Open a new PowerShell 7 console, not one opened with **Run as administrator**, and run this there.
>
> This is now your test console, so give it the `sshepherd` alias again, as step 2 of 00. Before You Start does.

Nothing there says to change to the root of the repository first, so even a tester who reads the note and runs step 2 of `00. Before You Start` from the new console's starting folder gets an error.

A tester who misses it finds out one test later, when the next `sshepherd` command is not recognised.

This breaks the rules in the mdbook-manual-tests `reference/conventions.md`, under "Steps":

- "Each step does one action": these steps open a console, set an alias and check `SSH_AUTH_SOCK`.
- Callouts qualify a command or a result. These notes hold actions the tester must take.

## Where it happens

### Must fix: a new console with no alias step

| Doc | Step | Used by |
| --- | --- | --- |
| `common/teardown/default-agent.md` | 2. Check SSH_AUTH_SOCK in a new console | `01-status/01` |
| `common/teardown/recorded-default-agent.md` | 4. Check SSH_AUTH_SOCK in a new console | `03-start-and-stop/02` |
| `common/teardown/stopped-default-agent.md` | 4. Check SSH_AUTH_SOCK in a new console | `03-start-and-stop/04`, `05` |
| `common/teardown/disabled-stopped-default-agent.md` | 5. Check SSH_AUTH_SOCK in a new console | `04-enable-and-disable/02`, `04` |
| `common/teardown/recorded-default-agent-and-key-g.md` | 9. Check SSH_AUTH_SOCK in a new console | `04-enable-and-disable/01` |
| `common/setup/administrator-console-and-sole-agent.md` | 1. Check this console is elevated, in its `[!NOTE]` | `13-elevation/05` |

In the five teardowns, the console the test closes is the test console, and the new one becomes the test console for every test after it.

In the administrator setup, the new console is where `13-elevation/05` step 1 runs `sshepherd status --elevate`.

### Reword: recovery when a check fails

These `[!WARNING]`s tell the tester to open another console only when a check fails.
A `[!WARNING]` is the right place for that, but "set the `sshepherd` alias as 00. Before You Start says" does not name the step:

- `common/setup/administrator-console-and-sole-agent.md`, step 1, if it prints `False` (this one is replaced by the rewrite below).
- `common/setup/backed-up-ssh-config-and-pageant-not-running.md`, line 47.
- `common/setup/git-agent-in-git-bash.md`, line 47.
- `common/setup/ordinary-console-and-recorded-agent.md`, line 19.
- `common/setup/ordinary-console-and-sole-agent.md`, line 21.
- `common/setup/ordinary-console-recorded-agent-keys-and-added-key-v.md`, line 19.
- `common/setup/pageant-not-running.md`, line 47.
- `common/setup/stopped-disabled-agent-and-app-agent.md`, line 65.
- `common/setup/unset-ssh-auth-sock-and-free-test-pipe.md`, lines 33 and 90.

### Reword: the rule in 00. Before You Start

Step 2's `[!NOTE]`, line 93 of `00-before-you-start/00-before-you-start.md`, makes the tester responsible for remembering the alias in every new console:

> The alias lasts until you close the console, so in every new console a test opens, change to the root of the repository and run this again.

### Not changed

- Consoles opened with **Run as administrator** in the teardowns and in steps 4 and 5 of `00. Before You Start`: they run no `sshepherd` command, and already say "It does not use `sshepherd`, so that console needs no alias."
- `common/teardown/administrator-console-and-sole-agent.md`: it closes the administrator console and leaves the ordinary test console, which still has its alias.
- `14-other-agents/01`: it runs the build by its path in Git Bash, not by the alias.
- `00. Before You Start` step 1's "Run this at the root of the sshepherd repository": `cargo build` fails at once anywhere else, and adding a step there would renumber steps 3 to 6, which fifteen setup docs link to by number.

## The fix

### The three new steps

In each of the five teardowns, insert these three steps directly after its "Close the test console" step, as steps N+1 to N+3, where N is the number of that step.

````markdown
### N+1. Open a new test console

> [!WHY]
>
> The rest of this teardown, and the tests after it, run in this console.

> [!NOTE]
>
> Open a PowerShell 7 console, not one opened with **Run as administrator**.

> [!EXPECTED]
>
> A new PowerShell 7 console window opens.

### N+2. Change to the root of the repository

> [!WHY]
>
> Step N+3 finds the build by its path from the root of the repository.

> [!NOTE]
>
> Change to the root of the sshepherd repository, the folder you built in step 1 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md).

> [!EXPECTED]
>
> The prompt ends with the path of the repository's root folder.

### N+3. Let this console run the build as sshepherd

> [!WHY]
>
> The tests after this one type `sshepherd`, and a new console has no alias.

```powershell shell-windows
Set-Alias sshepherd (Resolve-Path .\target\release\sshepherd.exe)
```

> [!WARNING]
>
> If it prints an error, this console is not at the root of the repository: do step N+2 again, then this step.

```text expected-result __unverified__
```
````

Write the real numbers in place of N+1, N+2 and N+3, in the headings and in the text of steps N+2 and N+3.

The "Check SSH_AUTH_SOCK in a new console" step moves to N+4 and keeps its title, `[!WHY]`, command and results.
Its `[!NOTE]` becomes:

```markdown
> [!NOTE]
>
> Run this in the console you opened in step N+1.
```

Its `[!WHY]` and results refer to the setup's steps, which do not change.
No other page refers to the renumbered steps.

| Doc | Close step N | New steps | Check step |
| --- | --- | --- | --- |
| `common/teardown/default-agent.md` | 1 | 2, 3, 4 | 2 becomes 5 |
| `common/teardown/recorded-default-agent.md` | 3 | 4, 5, 6 | 4 becomes 7 |
| `common/teardown/stopped-default-agent.md` | 3 | 4, 5, 6 | 4 becomes 7 |
| `common/teardown/disabled-stopped-default-agent.md` | 4 | 5, 6, 7 | 5 becomes 8 |
| `common/teardown/recorded-default-agent-and-key-g.md` | 8 | 9, 10, 11 | 9 becomes 12 |

The empty result of step N+3 carries `__unverified__`, as `reference/conventions.md` requires of every literal result Claude writes, even though the same command's empty result in `00. Before You Start` was captured.

### The teardowns' Purpose cards

In each `[!PURPOSE]`, replace "then gets `SSH_AUTH_SOCK` back" with "then opens a new test console, gives it the `sshepherd` alias, gets `SSH_AUTH_SOCK` back there".

In `common/teardown/default-agent.md`, whose sentence starts with "Gets", replace it with:

> Opens a new test console and gives it the `sshepherd` alias, then checks that `SSH_AUTH_SOCK` there is back to what the setup recorded.

### The Administrator Console And Sole Agent setup

Rewrite `common/setup/administrator-console-and-sole-agent.md` so that steps 1 to 3 open the console and set the alias, and the old steps 1 to 4 become 4 to 7.

New `[!PURPOSE]`:

> Opens a console with **Run as administrator** and gives it the `sshepherd` alias, then checks that console is elevated, that no other SSH agent is running, `ssh` has no `IdentityAgent` setting and `SSH_AUTH_SOCK` is not set in it.

New steps 1 to 3:

````markdown
### 1. Open a console with Run as administrator

> [!WHY]
>
> The test checks `--elevate` in a console that already has administrator rights.

> [!NOTE]
>
> Open a PowerShell 7 console with **Run as administrator**, and approve the UAC prompt.
>
> Keep your ordinary test console open: the tests after this one run there.

> [!WARNING]
>
> If you decline the UAC prompt, no administrator console opens and nothing has changed: do this step again and approve it.

> [!EXPECTED]
>
> A new PowerShell 7 console window opens.

### 2. Change to the root of the repository

> [!WHY]
>
> Step 3 finds the build by its path from the root of the repository.

> [!NOTE]
>
> Run this in the console you opened in step 1.
>
> Change to the root of the sshepherd repository, the folder you built in step 1 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md).

> [!EXPECTED]
>
> The prompt ends with the path of the repository's root folder.

### 3. Let this console run the build as sshepherd

> [!WHY]
>
> The test runs `sshepherd` in this console, and a new console has no alias.

```powershell shell-windows
Set-Alias sshepherd (Resolve-Path .\target\release\sshepherd.exe)
```

> [!WARNING]
>
> If it prints an error, this console is not at the root of the repository: do step 2 again, then this step.

```text expected-result __unverified__
```
````

Old step 1 becomes step 4, "Check this console is elevated".
Delete its `[!NOTE]` (lines 13 to 21): steps 1 to 3 now hold all of it.
Its `[!WHY]` becomes:

> This checks that step 1 opened the console with administrator rights.

Its `[!WARNING]` becomes:

> If it prints `False`, this console is not elevated: close it, and do steps 1 to 3 again.
>
> Do not go on until it prints `True`.

Old steps 2, 3 and 4 become 5, 6 and 7, unchanged.

### The recovery warnings

In each of the recovery `[!WARNING]`s listed under "Reword: recovery when a check fails", replace:

> set the `sshepherd` alias as [00. Before You Start](../../00-before-you-start/00-before-you-start.md) says

with:

> run step 2 of [00. Before You Start](../../00-before-you-start/00-before-you-start.md) there

Leave the rest of each warning as it is.

### 00. Before You Start

Replace the second sentence of step 2's `[!NOTE]`, line 93, with:

> The alias lasts until you close the console: every doc that has you open a new test console gives it the alias again in its own steps.

### The Common README tables

In `common/teardown/README.md`, the "What it does" column:

| Doc | New text |
| --- | --- |
| Default Agent Teardown | Opens a new test console with the `sshepherd` alias, and checks `SSH_AUTH_SOCK` there matches what the setup recorded. |
| Recorded Default Agent Teardown | Starts the agent if it is stopped, deletes the record and checks the agent, then opens a new test console with the `sshepherd` alias and checks `SSH_AUTH_SOCK` there. |
| Stopped Default Agent Teardown | Starts the agent, deletes the record and checks the agent, then opens a new test console with the `sshepherd` alias and checks `SSH_AUTH_SOCK` there. |
| Disabled Stopped Default Agent Teardown | Puts back the recorded state and startup type in a **Run as administrator** console and checks the agent, then opens a new test console with the `sshepherd` alias and checks `SSH_AUTH_SOCK` there. |
| Recorded Default Agent And Key G Teardown | Puts back the recorded state and startup type in a **Run as administrator** console, takes `sshepherd-test-g` out of the agent and deletes its files, checks the agent's keys, then opens a new test console with the `sshepherd` alias and checks `SSH_AUTH_SOCK` there. |

In `common/setup/README.md`:

| Doc | New text |
| --- | --- |
| Administrator Console And Sole Agent Setup | Opens an administrator console with the `sshepherd` alias, and checks `ssh` uses only the Windows agent there. |

The Used by columns do not change.

## Order of work

1. The five teardowns, one at a time.
2. The Administrator Console And Sole Agent setup.
3. The recovery warnings.
4. `00. Before You Start`.
5. The two Common README tables.

Run `mdbook build docs/mdbook` after each, and it must exit 0 before the next starts.

Never run a test page, a setup doc or a teardown doc.

Do not touch the expected results the tester has already captured, including the uncommitted ones in `02-command-line/03`, `02-command-line/04`, `common/setup/recorded-default-agent.md` and `common/teardown/recorded-default-agent.md`.

## Before reporting done

- `mdbook build docs/mdbook` exits 0.
- No page says "give it the `sshepherd` alias again" or "set the `sshepherd` alias as": `grep -rn "alias again\|alias as" docs/mdbook/src/manual-testing` prints nothing.
- Every step that opens a console the tester runs `sshepherd` in is followed by a "Change to the root of the repository" step and a "Let this console run the build as sshepherd" step.
- In each changed doc, the step numbers run 1, 2, 3 … with no gap, and every "step N" in it points at the step it meant before the change.

The report lists each doc changed, its old and new step numbers, and anything this plan did not settle.
