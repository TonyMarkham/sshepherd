# Fix: The Over-Engineered Doc Stack

## Book

`docs/mdbook`, the book whose `book.toml` is `docs/mdbook/book.toml`. Not the legacy book in `docs/`.

It is not a runbook book: it has no `runbook/` directory, so `runbook check` does not apply.

Every path below is relative to `docs/mdbook/src/manual-testing/`, unless it starts with `docs/` or `.claude/`.

## Platforms

Windows.

## Where this comes from

The user's review of the doc stack:

- Before You Start should only make sure the repository compiles.
- Before You Start gets a separate page for each SSH agent the tests use.
  The parts of `14. Other Agents` that set up those agents move there.
- Before You Start sets no alias: a console does not last between tests.
- Every doc sets the `sshepherd` alias before the first command that needs it.
- Teardowns tear down.

## The baseline

Before You Start gets the machine into one state for the whole run: the baseline.
Each setup doc changes the machine from the baseline into what its test needs, and each teardown doc puts it back to the baseline.
Nothing puts the machine back to how it was before Before You Start: that change stays, and the Windows SSH Agent page says so.

The baseline is:

- the `ssh-agent` service Running, with startup type Automatic;
- your `.ssh` folder exists;
- no SSH agent running other than the Windows service, and no other program serving its pipe;
- `ssh` has no `IdentityAgent` setting;
- `SSH_AUTH_SOCK` not set for your account or the machine, so no new console has it;
- no file named `sshepherd-test-…` in your `.ssh` folder or your temporary folder;
- for each optional agent you have, that agent installed and not running.

The baseline does not cover the agent's keys: they are your own.
Setups that need to compare them still record them, and teardowns still check them against that record.

## Before You Start

### 00. Before You Start

`00-before-you-start/00-before-you-start.md` keeps only step 1, Build the version under test, with its captured result.

- Step 2, the alias, is deleted.
  The setup docs now set the alias: see "The alias" below.
- Steps 3 to 6, the agent, move to `01. Windows SSH Agent` with their captured results.
- `[!PURPOSE]`:
  - The OpenSSH Client bullet, and "If the agent is not already running … no doc puts the agent back", move to `01. Windows SSH Agent`.
  - "The steps below done: the build, the `sshepherd` alias …" becomes: the build, from step 1 below, and the page below for each SSH agent you test with.
  - "Each test's setup doc records what the test changes, and its teardown doc puts it back" becomes: each test's setup doc prepares what the test needs, and its teardown doc puts the machine back as the Before You Start pages left it.
  - Keep the rest: PowerShell 7.3, the Administrators group, what the tests change, what to do when a step fails or you stop, code locations, unverified results, and standard error.
- `[!IMPORTANT]`: keep "Run them in an ordinary PowerShell 7 console, not one opened with **Run as administrator**." Delete "This is the console you run the tests in."
- `[!NEXT]` goes to `01. Windows SSH Agent`.

### The agent pages

Add one page per SSH agent to `00-before-you-start/`.
Each page follows "Steps" in the conventions, and has a `[!PURPOSE]` and a `[!NEXT]` but no `[!SETUP]` or `[!TEARDOWN]`.
Each page can be run again at any time: a teardown's last step sends the tester back to it when the machine is not at the baseline.

| File | Title | Needed by |
| --- | --- | --- |
| `01-windows-ssh-agent.md` | `01. Windows SSH Agent` | Every test |
| `02-git-for-windows-agent.md` | `02. Git For Windows Agent` | `14-other-agents/01`, `02` |
| `03-pageant.md` | `03. Pageant` | `14-other-agents/03`, `04` |
| `04-one-password-or-bitwarden.md` | `04. 1Password Or Bitwarden` | `14-other-agents/06` |

`02`, `03` and `04` are optional.
Each one's `[!PURPOSE]` names the tests that need it, and says that a tester without that program skips this page and those tests.

#### 01. Windows SSH Agent

`[!PURPOSE]`: the OpenSSH Client bullet and the "If the agent is not already running … no doc puts the agent back" lines from `00. Before You Start`, and a line saying that these steps set the baseline every teardown puts the machine back to.

Steps, in this order:

1. Check that the OpenSSH Client feature is installed: `Test-Path` on `ssh-add.exe` and `ssh-keygen.exe` in `$env:SystemRoot\System32\OpenSSH`.
2. to 5. Old steps 3 to 6 of `00. Before You Start`, with their callouts and captured results unchanged apart from step numbers.
   The `[!CAUTION]` and the `[!WARNING]` that point at "step 4", "steps 4, 5 and 6" and "steps 4 and 5" get the new numbers.
6. Make your `.ssh` folder if it is not there, and show that it is.
7. Check that no other SSH agent is running: Default Agent Setup step 1, with its command, warning and result.
8. Check that `ssh` has no `IdentityAgent` setting: Default Agent Setup step 2, with its command, warning and result.
9. Check that `SSH_AUTH_SOCK` is not set for your account or the machine, with `[Environment]::GetEnvironmentVariable` for `User` and `Machine`.
   Its `[!WARNING]` says the tests need it unset there, and to stop if it is set.

#### 02. Git For Windows Agent

Steps, moved from Git Agent In Git Bash Setup:

1. Check you have Git for Windows: its step 1.
   The skip warning names `14-other-agents/01` and `02`.
2. Check that a new Git Bash window has no agent: its step 7.

#### 03. Pageant

Steps, moved from Pageant Not Running Setup:

1. Check you have PuTTY 0.75 or later: its step 1.
   The skip warning names `14-other-agents/03` and `04`.

Pageant not running is checked by step 7 of `01. Windows SSH Agent`.

#### 04. 1Password Or Bitwarden

Steps, moved from Stopped Disabled Agent And App Agent Setup:

1. Check you have 1Password or Bitwarden: its step 1.
   The skip warning names `14-other-agents/06`.
2. Check the app's SSH agent setting is off: its step 2.

The `[!PURPOSE]` says step 2 applies to everyone who has either app, even someone skipping `14-other-agents/06`: the app's agent and the Windows service serve the same pipe.

### Summaries and Next

- `00-before-you-start/README.md`: one row for each of the five pages.
  Its `[!PURPOSE]` becomes: Before the first test, build the version under test, and set up each SSH agent the tests use.
- `README.md`, Features table, the `00. Before You Start` row: What every test needs, the build, and each SSH agent the tests use.
- `docs/mdbook/src/SUMMARY.md`: the four pages, after `00. Before You Start`, in number order.
- `[!NEXT]`: `00` goes to `01`, `01` to `02`, `02` to `03`, `03` to `04`, and `04` to `01. Status`.

## The alias

Every setup doc whose own steps, test or teardown type `sshepherd` sets the alias, in this step, before its first step that runs `sshepherd`:

````markdown
### N. Let this console run the build as sshepherd

> [!WHY]
>
> The rest of this setup, the test and its teardown type `sshepherd`, which a new console does not know.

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
````

- It is the setup's step 1, unless the setup opens or checks a console first.
  Then it comes straight after those steps, in the console the test runs `sshepherd` in.
- Its result carries `__unverified__`, as the conventions require of every literal result Claude writes, even though the same command's empty result in `00. Before You Start` was captured.
- The six tests whose `[!SETUP]` says `No setup is needed.` all type `sshepherd`: `02-command-line/01` to `04`, `04-enable-and-disable/05` and `05-autostart/04`.
  They link a new setup doc, `common/setup/alias.md`, `# Alias Setup`. It holds only the alias step, and its `[!PURPOSE]` says it changes nothing a teardown undoes, so it has no teardown doc.
- `14-other-agents/01` runs the build by its path in Git Bash, not through the alias.
  Its setup still sets the alias, because `14-other-agents/02` shares that setup and types `sshepherd`.

No teardown opens a console that runs `sshepherd`, so no teardown sets the alias.

## Setup docs

Apply these to every doc in `common/setup/`.

### What a setup no longer does

Delete every step that checks or records what the baseline already makes true:

- Check your .ssh folder exists (40 docs).
- Check SSH_AUTH_SOCK is not set (48), Record SSH_AUTH_SOCK (5), Take SSH_AUTH_SOCK out of this console (5), and Record that SSH_AUTH_SOCK is not set (1).
- Check the agent is running and enabled (19), and Check the agent is running (3).
- Record the agent's state and startup type (17).
- Check that no other SSH agent is running (12), and Check that ssh has no IdentityAgent setting (13).
- Check you have Git for Windows, Check you have PuTTY 0.75 or later (2), Check you have 1Password or Bitwarden, Check the app's SSH agent setting is off, and Check that a new Git Bash window has no agent: these move to the agent pages.
- Record that Pageant is not running, and the `sshepherd-test-find-pageant.txt` record it writes.

The four steps titled "Take SSH_AUTH_SOCK out, then check what is left and what the teardown can add back" lose only the `SSH_AUTH_SOCK` part. The rest stays.

Delete every step that checks the tester's report rather than the machine: "Check that 01. Report A Running Agent has passed", "Check that 01. Add By Private Key File has passed", "Check that the tests keys add-new builds on have passed", and "Check that 01. Report A Running Agent and 03. Find Pageant have passed".

Keep "Check this console is not elevated" and "Check this console is elevated": the console is not part of the baseline, and `13. Elevation` depends on it.
In their `[!WARNING]`, replace "open an ordinary one, change to the root of the repository, set the `sshepherd` alias as 00. Before You Start says, and check again" with "open an ordinary one, and start this setup again".
The alias step after them sets the alias in the new console.

### Records

- `sshepherd-test-agent.txt` goes everywhere: no setup writes it, and no teardown reads it.
  The teardown puts back the baseline, which it already knows.
- So do the guards that read it: "is left from an earlier test; run the … first", and "the agent is … not Running Automatic as Before You Start needs".
- Keep the records of things only the setup can know: `sshepherd-test-agent-keys.txt`, `sshepherd-test-agent-key-files.txt`, `sshepherd-test-standard-keys.txt`, `sshepherd-test-git-agent.txt`, `sshepherd-test-pageant.txt` (the `~/.ssh/config` backup), and `SSHEPHERD_TEST_USERPROFILE`.
- A setup still stops when a test file from an earlier run is in the way, as the conventions require, and names its own teardown.

### What a setup still does

The steps that change the machine for the test stay unchanged: stopping, disabling, turning autostart off, making and adding test keys, emptying the agent, starting Git's agent or Pageant, backing up `~/.ssh/config`, pointing `USERPROFILE` at an empty folder.
So do "Record the keys the agent holds" and "Record the agent's keys": the baseline does not cover your keys.

Every remaining reference to "steps 3 to 6 of 00. Before You Start" becomes "run [01. Windows SSH Agent](../../00-before-you-start/01-windows-ssh-agent.md) again".

## Teardown docs

Apply these to every doc in `common/teardown/`.
A teardown puts the machine back to the baseline, whether the test passed, failed or stopped part way, and whatever its setup managed to do.

- **The agent first.**
  When the setup or the test can change the startup type, step 1 runs `Set-Service ssh-agent -StartupType Automatic` and `Start-Service ssh-agent` in one `[!ELEVATED]` box.
  Otherwise, step 1 runs `Start-Service ssh-agent` when the setup or test can stop the agent.
  Both run unconditionally, with no record read: starting a running service does nothing.
- **No bouncing.**
  No `throw` that sends the tester to another step or another teardown, such as "the agent is not running … run `sshepherd start`, then this block again", or "the startup type is not Automatic, so the record is another test's".
  No step titled "Only if step N stopped because the agent is not running: start it": step 1 has already started it.
- **No "nothing to put back".**
  A missing record skips only what that record was needed for. The rest of the teardown still runs.
- **Put things back where they are.**
  No teardown closes the test console to get `SSH_AUTH_SOCK` back: under the baseline it is not set.
  Delete "Close the test console" and "Check SSH_AUTH_SOCK in a new console" from Default Agent, Recorded Default Agent, Stopped Default Agent, Disabled Stopped Default Agent, and Recorded Default Agent And Key G.
  A test that sets `SSH_AUTH_SOCK` in its console has a teardown step that removes it there.
- **Standard commands.**
  Teardowns use Windows and OpenSSH commands, not `sshepherd`, so they work when the build under test does not.
- **The tester does only what a command can't.**
  No "note it in your report" or "delete it by hand" for something a command could do.
  These stay: typing your passphrases when your own keys are added back, and the warning for a key whose files are gone.
- **Keep the key-file safety.**
  A test key's files are deleted only once the agent no longer holds that key.
  Keep the `the agent still holds …` stop and its warning.
- **End at the baseline.**
  The last steps confirm it: `Get-Service ssh-agent` shows `Running Automatic`, the test's files are gone, the agent holds the keys the setup recorded, and any agent the test started is gone.
  The last confirming step's `[!WARNING]` says: if it differs, do not start the next test; run this teardown again, then the Before You Start page that sets what still differs.

Each teardown's `[!PURPOSE]` says what it puts back, and keeps "Run it even if a step of the test failed, or you stopped part way."

## Merging, renaming and deleting docs

Once the rules above are applied, some docs do the same thing, and some names say what a doc no longer does.

- A setup doc left with only the alias step is deleted, and its tests link Alias Setup.
  This is expected for Default Agent Setup and Running Agent Setup.
- A teardown doc left with nothing to do is deleted, and its tests' `[!TEARDOWN]` says `No teardown is needed.`
  This is expected for Default Agent Teardown.
- Docs that end up doing the same thing are merged into one, and their tests link it.
  This is expected for Stopped Agent and Stopped Default Agent.
- A doc whose name says something it no longer does, such as "recorded agent" when it records no agent state, or "default agent", is renamed after what it now does, following the conventions on themes.
  Its setup and teardown are renamed together.

Every merge, rename and deletion updates the tests' `[!SETUP]` and `[!TEARDOWN]`, `common/setup/README.md`, `common/teardown/README.md` and `docs/mdbook/src/SUMMARY.md`.

## Test pages

- `[!SETUP]` and `[!TEARDOWN]` follow the merges, renames and deletions, and the six tests above link Alias Setup.
- `02-command-line/04-missing-argument-is-named.md`, line 59: "the state 00. Before You Start requires" becomes "the state [01. Windows SSH Agent](../00-before-you-start/01-windows-ssh-agent.md) sets up".

## Step references

151 references in 75 files name a step of a setup or teardown by number, such as "step 3 of the setup".
Deleting and adding steps renumbers them.

- Every reference that is left points at the step it meant before the change.
- A reference to a deleted step is reworded to what it relied on, such as "the baseline" or "01. Windows SSH Agent", or removed, if the step it pointed at no longer matters.
- Within each changed doc, step numbers run 1, 2, 3 … with no gap.

## Expected results

- A step that moves keeps its result exactly, captured or not.
- Results Claude writes carry `__unverified__`.
- Never touch a captured result in a step that stays.
- When a step with a captured result is deleted, list it in the report.

## Order of work

1. Before You Start: `00. Before You Start`, the four agent pages, `00-before-you-start/README.md`, the section `README.md`, `SUMMARY.md` and the `[!NEXT]` chain.
2. Alias Setup, its `common/setup/README.md` row, and the six tests that link it.
3. Features `01` to `14`, one at a time. For each feature, change every setup and teardown doc its tests link that no earlier feature has changed, then the feature's test pages.
4. Merging, renaming and deleting docs.
5. `common/setup/README.md` and `common/teardown/README.md`: the What it does column for every changed doc, and Used by for every relinked test.

Run `mdbook build docs/mdbook` after each feature and each numbered item.
It must exit 0 before the next starts.

Never run a test page, a setup doc or a teardown doc.

## Before reporting done

- `mdbook build docs/mdbook` exits 0.
- `grep -rn "steps 3 to 6\|alias again\|alias as\|sshepherd-test-agent\.txt\|sshepherd-test-find-pageant\|nothing to put back\|has passed" docs/mdbook/src/manual-testing` prints nothing.
- `grep -rn "^### .*Only if step .* stopped" docs/mdbook/src/manual-testing/common/teardown` prints nothing.
- Every setup doc whose steps, test or teardown type `sshepherd` has the alias step before its first `sshepherd` command, and no other doc runs `sshepherd` without one before it.
- Every teardown ends by confirming the baseline.
- Every step reference points at the step it meant.
- Following `[!NEXT]` from `README.md` visits every page in `SUMMARY.md` order and ends back at `Manual Testing`.

The report lists:

- each doc merged, renamed or deleted, and the tests relinked;
- each step reference reworded or removed;
- each captured result deleted with its step;
- anything the code or this plan did not settle.

## sshepherd's AGENTS.md

Its rule to show the exact change and wait for a yes before editing a file governs interactive sessions with the user.
This run is unattended, so that rule does not apply to it. Every other rule in it does.

## Deviations from the mdbook skills

- `00-before-you-start/` holds four agent pages, `01-` to `04-`, after `00-before-you-start.md`.
  The conventions allow only `README.md` and `00-before-you-start.md` there.
  The skill is generic, so it is not changed.
