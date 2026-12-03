PASS:
- 003

BLOCKING:
none

MATERIAL:
1. crates/cli/src/commands/command.rs:376-387 — no test covers `start` printing the `sshepherd config` note after the "already running" line (D5). Tests cover `ssh_note` alone, and manual test 03-start-and-stop/05 checks only the "started" path.
   breaks: if the note disappeared from the already-running path, nothing would fail. Users whose agent already runs at boot (the usual state after `setup`) and whose ssh points at another agent would never be told to run `sshepherd config`.

2. crates/cli/src/commands/config_command.rs:137-164 — `write` creates `config.sshepherd-new` fresh and renames it over `~/.ssh/config`. The user's file loses its own DACL and owner and takes on whatever the `.ssh` folder passes down. This was reproduced: an owner-only ACL became the folder's inherited set, including `Everyone:(R)`. No test or doc mentions it.
   breaks: the first `config` add or update widens who can read or edit the file, and the old ACL is lost for good. Users who narrowed this one file's ACL (the usual fix for Win32-OpenSSH's "Bad permissions" error) are hit. If write is inherited, other accounts can edit directives `ssh` runs, or OpenSSH refuses the file and every `ssh` fails.
   remedies: give the pending file the target's security descriptor before the rename; or replace with `ReplaceFileW`, which keeps the target's ACL. Either way keep the atomic write the augmentation requires.

3. crates/cli/src/commands/config_command.rs:64-111 and crates/cli/src/commands/env_command.rs:39-60 — no test drives `config()` or `env()`. Nothing would fail if `config --dry-run`, or the up-to-date and nothing-to-add results, wrote the file. The same goes for `env` starting the agent or printing anything before the shell name is checked.
   breaks: a user previewing with `config --dry-run` could have `~/.ssh/config` rewritten, against PLAN.md's rule that file-writing features offer `--dry-run`. A user running `eval "$(sshepherd env --start)"` could have partial or stray output run by their shell, against PLAN.md's "nothing is printed to standard output on an error".

4. crates/platform/src/backend/windows_backend.rs:199-247 and crates/platform/src/backend/windows_setup.rs:139 — no test exercises the Windows side of `setup`:
   - `current_account`, the unsafe token read
   - the in-place checks inside `setup_changes` (:211, :215)
   - which action `make_setup_change` runs for each change
   - `allow_stop` returning early when the right is already there
   breaks: if any of these broke, `setup` could print "already in place" and exit 0 while the agent stays disabled or doesn't start at boot. It could also ask for UAC for nothing, or write the wrong SID into the ACE. Only the manual tests in 15-setup would catch it, and they are unverified and have never been run.

5. PLAN.md (the "Admin needed for" row of "How the platforms differ", and the `status` definition's "Admin: Not required"), and PLAN_win.md's `status` section, against crates/platform/src/backend/windows_backend.rs:98 — `status` opens the service with QUERY_CONFIG. Under the default DACL, only interactive and service logons have that right.
   breaks: on a machine `setup` hasn't touched, `status`, `start` and `stop` fail with "status needs administrator rights" in a scheduled task or batch logon. The docs say this can't happen.
   remedies: have the docs say which sessions need `setup` first; or have `status` fall back to QUERY_STATUS alone when QUERY_CONFIG is refused.

6. PLAN.md (the paragraph after "Every feature on every OS", and "Tests that cover every OS") and PLAN_win.md's progress paragraph — the test counts per crate are from before the tests added since. Stage 5.2 and 5.3 of the plan require the counts `cargo test --workspace` reports.
   breaks: Stage 5.2 and 5.3 are not done, and readers of both plans get test counts the build does not produce.

NEEDS_DECISION:
none

UNRESOLVED_COUNT:
- 6
