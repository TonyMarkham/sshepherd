PASS:
- 001

BLOCKING:
none

MATERIAL:
1. crates/cli/src/commands/config_command.rs:131-132 — `config` rewrites `~/.ssh/config` with `fs::write`, which truncates the file in place before writing, with no temp-file-and-rename and no backup.
   breaks: if the write fails after the truncate (disk full, process killed, power loss), the user loses their whole SSH config, not just the block, against PLAN.md's "Nothing hard to undo without asking" rule.

2. crates/cli/src/commands/config_command.rs:24-26 — the doc comment on `UP_TO_DATE_PREFIX` says the path comes first, but the code (:77) prints the prefix before the path.
   breaks: a maintainer editing config's messages from the comment gets the placement backwards.

3. crates/core/src/ssh_config/managed_block.rs:68-69, :92-98, :152 — `find` does not skip a UTF-8 byte order mark but `apply_to` does, so `config_action` (config_command.rs:74/:118) decides on a different reading of the file than the write (:96) uses. No test has a BOM, though PLAN.md:919 and PLAN_win.md:412 say BOM handling is built.
   breaks: for users whose `~/.ssh/config` starts with a BOM, a current block is never reported "up to date", a stale one is "added" not "updated" (or left alone), and `config --dry-run` exits 0 on an unterminated block that the real run refuses.

4. crates/platform/src/backend/windows_setup.rs:114-118 and PLAN_win.md:211 — they say `LC`/`RP` in `STOP_ACE_RIGHTS` let stop work outside the Interactive group, but `sshepherd stop` first calls `status`, which opens the service with QUERY_CONFIG (`CC`, windows_backend.rs:98), and the ACE doesn't grant that.
   breaks: a user outside the Interactive group (an SSH-server session, a batch or scheduled-task logon) still gets "status needs administrator rights" from `stop` after `setup` said it let them stop without admin.
   remedies: add `CC` to the ACE; or correct the comment and PLAN_win.md to state the real limit.

5. crates/cli/src/commands/setup_command.rs:105-119 — `relaunch_arguments` (the D8 `--account <SID>` hand-off) and `relaunch_elevated`'s placement of it before `--attach-console` are not called by any test. command_line.rs:99 only quotes a hand-written array. PLAN_win.md:30, :239 and PLAN.md:1078 record it as unit-tested.
   breaks: a regression (empty Vec, wrong flag, wrong SID, wrong order) passes the full gate. Under over-the-shoulder UAC the stop ACE then goes to the approving administrator, and `setup` still reports "changed:" while the user can't `stop` without admin.

6. crates/cli/src/commands/setup_command.rs:57-89, crates/cli/src/main.rs:65, crates/cli/src/commands/command.rs:403-408, crates/platform/src/backend/windows_backend.rs:126/:250 — no test drives `setup`'s decision flow (all-in-place exits 0 without elevating, `--dry-run` before elevation, NeedsElevation without `--elevate`, relaunched copy skips the list, stop at first failure), main.rs's setup bypass, `ssh_note`'s polarity (D5), or `wait_for_pipe` (D6).
   breaks: e.g. moving the `dry_run` check below the elevation branch makes `setup --dry-run --elevate` rewrite the service DACL, or flipping `ssh_note` prints the config note on every `start`, and the gate still passes.

7. docs/mdbook/src/manual-testing/02-command-line/01-help-lists-the-commands.md:21-38, :52-69 — the captured `--help` output no longer matches: `setup`, `config`, `env` and `sudo-env` are missing. The blocks are captured output, which conventions.md says is never silently replaced.
   breaks: the next tester running this page sees steps 1 and 2 fail and reports a regression that isn't one.

8. README_win.md:67 — says `keys add-new` asks for the passphrase twice, but `ssh-keygen` asks twice (enter and confirm) and `ssh-add` asks once more: three prompts.
   breaks: the README's first-time reader meets a prompt the guide said wouldn't come and can't tell whether key creation went wrong.

NEEDS_DECISION:
none

UNRESOLVED_COUNT:
- 8
