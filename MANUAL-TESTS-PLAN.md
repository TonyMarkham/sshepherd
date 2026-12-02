# Manual Tests: Every Feature

## Book

`docs/mdbook`, the book whose `book.toml` is `docs/mdbook/book.toml`. Not the legacy book in `docs/`.

It is not a runbook book: it has no `runbook/` directory, so `runbook check` does not apply.

## Platforms

Windows.

## Where the tests come from

The legacy book, `docs/src/manual-testing/`, has features `01` to `14`.
`docs/mdbook` already has `00. Before You Start` and `01. Status`, written to the skills.

This run writes features `02` to `14` into `docs/mdbook/src/manual-testing/`, one legacy page at a time, following "Bringing existing pages up to these conventions" in the mdbook-manual-tests `reference/conventions.md`.

Leave the legacy book in `docs/` unchanged.

Before writing a test, read its legacy page whole, and the code behind it.
Every command, path, option and output on the new page comes from the current code, the legacy page, `PLAN.md`, `PLAN_win.md`, or is a standard Windows command.

## Features and tests

The list below is the agreed list for step 4 of "Set up the section" in the mdbook-manual-tests skill.
Keep each feature's and test's number, title and file name exactly as the legacy book has them.
Do not split, merge, add or drop tests.

### 02. Command Line

1. Help Lists The Commands
2. Show The Version
3. An Unknown Command Is Named
4. A Missing Argument Is Named

### 03. Start And Stop

1. Start When Already Running
2. Stop A Running Agent
3. Stop When Already Stopped
4. Start A Stopped Agent
5. Start Warns When ssh Uses Another Agent

### 04. Enable And Disable

1. Disable A Running Agent
2. Report A Disabled Agent
3. Disable When Already Disabled
4. Enable Leaves Autostart Alone
5. Enable When Already Enabled

### 05. Autostart

1. Turn Autostart Off
2. Autostart Already Off
3. Turn Autostart On
4. Autostart Already On
5. Autostart Refuses A Disabled Agent

### 06. List Keys

1. List Key Files And Agent Keys
2. Skip A Damaged Key File
3. Note An Agent With No Keys
4. List Keys With A Stopped Agent
5. List Keys With A Disabled Agent

### 07. Generate Keys

1. Generate A Key In The .ssh Folder
2. Generate A Key With A Passphrase
3. Generate An ECDSA Key
4. Generate A Key With An Empty Comment
5. Generate A Key With The Default Comment
6. Generate An RSA Key At A Full Path
7. Generate Without A Running Agent
8. Refuse An Existing Key File
9. Refuse A Public Key Name
10. Generate Refuses Without A Terminal

### 08. Add Keys

1. Add By Private Key File
2. Add A Key Already Held
3. Add By Fingerprint
4. Add By Public Key File
5. Add Ignores SSH_AUTH_SOCK
6. Add With A Wrong Passphrase
7. Add A Missing Key File
8. Add An Unknown Fingerprint
9. Add The Standard Key Files
10. Refuse When There Are No Standard Key Files
11. Add A Damaged Key File
12. Add Refuses Without A Terminal
13. Keys Survive A Restart

### 09. Add A New Key

1. Make And Add A Key
2. Keep A Key That Was Not Added
3. Add New Refuses Without A Terminal

### 10. Remove Keys

1. Remove By Fingerprint
2. Remove A Key Not Held
3. Remove By Key File
4. Remove A Damaged Key File
5. Remove Needs A Key Or All
6. Remove Refuses A Key With All
7. A Removal Survives A Restart
8. Remove Every Key
9. Remove Every Key From An Empty Agent

### 11. Lock And Unlock

1. Lock Is Unsupported
2. Lock Refuses An Empty Passphrase
3. Lock Refuses Differing Passphrases
4. Unlock Is Unsupported
5. Lock And Unlock Refuse Without A Terminal

### 12. Refusals

1. Commands Refuse A Stopped Agent
2. Commands Refuse A Disabled Agent

### 13. Elevation

1. Refuse Without Elevate
2. Output Appears In The Same Console
3. Decline The Administrator Prompt
4. The Elevated Copy Sees Your Keys
5. No Prompt When Already An Administrator

### 14. Other Agents

1. Git For Windows Agent In Use
2. Git For Windows Agent Not In Use
3. Find Pageant
4. Pageant In Use
5. SSH_AUTH_SOCK Points At Nothing
6. 1Password Or Bitwarden In Use

## Moving the legacy content

- Each legacy test's Setup and Cleanup become setup and teardown docs in `common/setup/` and `common/teardown/`, one per theme.
  Reuse a doc, such as the existing Default Agent setup and teardown, when it prepares exactly what a test needs; otherwise write a new one.
- Each legacy feature's Shared Prerequisites become steps in the setup docs its tests link.
- Each legacy feature's Purpose becomes the `[!PURPOSE]` of its `README.md`, and its Tests table carries over.
  Its Order section is removed by the README shape in the conventions: run order is the numbering.
- Legacy expected results marked `__reconstructed__` get `__unverified__` instead.
  Legacy results with no marker were captured from a run: keep them exactly as they are.
  If the current code no longer prints a captured result, keep it anyway and list it in the report.
- Error results leave out the bracketed code location, with a `[!NOTE]` before the result saying so, as the legacy pages do.
- Every `[!WHY]` answers "why is this step in the procedure?" for the tester, in one short sentence: what the step checks about `sshepherd`, or what it sets up so a later check is valid.
  No product pitches, no restating the step title, no forced "must…, so…" shape, and no claim the code or docs do not support.

## The legacy cautions

These legacy pages open with a caution that a step, or the whole test, can't pass yet:

- `03-start-and-stop/05-start-warns-when-ssh-uses-another-agent.md`: not testable yet.
- `08-add-keys/11-add-a-damaged-key-file.md`: step 1.
- `09-add-new-key/02-keep-a-key-that-was-not-added.md`: step 2.
- `10-remove-keys/04-remove-a-damaged-key-file.md`: step 1.
- `11-lock-and-unlock/01` to `04`: step 2.

Check each against the current code.
If the code now does what the definition says, drop the caution and write the step to the definition.
If it still does not, keep the caution as a `[!CAUTION]` directly after the `[!PURPOSE]`, worded as the legacy page words it, and keep the step's own caution in that step.

## The existing pages

Change the pages already in `docs/mdbook` only where the new features need it:

- `src/SUMMARY.md`: add features `02` to `14` and every new setup and teardown doc.
- `src/manual-testing/README.md`: add features `02` to `14` to the Features table.
- `01-status/01-report-a-running-agent.md`: its `[!NEXT]` goes to `02. Command Line`.
- `common/setup/README.md` and `common/teardown/README.md`: a row for every new doc, and every test in Used by.
- `00-before-you-start/00-before-you-start.md`: add to its `[!PURPOSE]` what the legacy Before You Start asks of every test and the new page does not yet say:
  - PowerShell 7.3 or later, because earlier versions drop empty arguments such as `-N ''`;
  - an account in the Administrators group, which approves UAC prompts itself, for every test, not only steps 4 and 5;
  - the changes the tests make: stopping and starting the agent, its startup type, adding and removing keys, `sshepherd-test-…` files in `.ssh` and the temporary folder, and `10. Remove Keys` tests 08 and 09 taking your own keys out and asking you to add them back.

Do not add the legacy steps B5 to B7, which clear what an earlier run left.
Under the conventions, each setup doc stops when something from an earlier run is in the way, and names the teardown doc to run first.

`docs/mdbook/book.toml` changes only where the mdbook skills require it.

## Order of work

Write one feature at a time, `02` to `14`, each with its setup and teardown docs and every summary change it needs.
After each feature, run `mdbook build docs/mdbook`; it must exit 0 before the next feature starts.

Never run a test page, a setup doc or a teardown doc.

## Before reporting done

- `mdbook build docs/mdbook` exits 0.
- Every legacy test page has a new page, and every line of the legacy page is accounted for: kept, moved to a setup or teardown doc, or removed by a named rule in the conventions.
- Following `[!NEXT]` from `src/manual-testing/README.md` visits every page in `SUMMARY.md` order and ends back at `Manual Testing`.

The report lists:

- each legacy caution kept or dropped, and why;
- each captured result the current code no longer prints;
- each test whose `[!PURPOSE]` could not name a single behaviour;
- anything the code did not settle, left as the legacy page had it.

## sshepherd's AGENTS.md

Its rule to show the exact change and wait for a yes before editing a file governs interactive sessions with the user.
This run is unattended, so that rule does not apply to it. Every other rule in it does.

## Deviations from the mdbook skills

- A test that still can't pass yet keeps a `[!CAUTION]` directly after its `[!PURPOSE]`.
  The conventions allow nothing there but a platforms `[!IMPORTANT]`; the tester must see it before running the setup.
