PASS:
- 003

FINDINGS_ANSWERED:
- 6 of 6

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md: read
- PLAN_win.md: read
- PLAN_win_finish.md (the plan): read
- aug-PLAN_win_finish.md (its augmentation): read
- .claude/skills/rust-standards/SKILL.md: read
- .claude/skills/mdbook-manual-tests/SKILL.md: read
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read

ACCEPTED:
- MATERIAL 1 — no test covers `start` printing the `sshepherd config` note after the "already running" line (D5).
  evidence: `start` (crates/cli/src/commands/command.rs:376-387, before this pass) printed `start_agent`'s line, then `ssh_note`. No test called `start` or `start_agent`. The tests in crates/cli/src/tests/command.rs called `ssh_note` alone. `FakeBackend::status` (crates/cli/src/tests/fake_backend.rs) always failed, so no test could reach the already-running path.
  fix: `start`'s two outputs now come from one function, `start_report` (crates/cli/src/commands/command.rs). It returns the line and the note, and both `start` and `env --start` print what it returns. So the note can't drift between the two commands, or between the two lines. `start_agent` became private. `FakeBackend` gained a `status` field (`None` still fails, so every earlier test behaves as before). New test `given_running_agent_that_ssh_misses_when_started_then_already_running_line_and_config_note` (crates/cli/src/tests/command.rs). The fake refuses `start`, so the result can only come from the already-running path, and the test asserts the line and the note. PLAN_win.md's `start` "Verified" and PLAN.md's "Tests that cover every OS" name it.

- MATERIAL 2 — `write` replaces `~/.ssh/config` with a new file, which takes the `.ssh` folder's inherited DACL instead of the file's own.
  evidence: before the fix, `write` (crates/cli/src/commands/config_command.rs) created `config.sshepherd-new` with `File::create`, then `fs::rename`d it over the target, copying no security. I reproduced the finding with a test before changing the code. A file whose DACL `icacls … /inheritance:r /grant:r *S-1-5-32-545:F` had set to `BUILTIN\Users:(F)` came back as `NT AUTHORITY\SYSTEM:(I)(F) BUILTIN\Administrators:(I)(F) DESKTOP-NEW\tony:(I)(F)` after `write`.
  fix: I took the first remedy: the pending file gets the target's DACL before the rename. I didn't use `ReplaceFileW`. Without a backup file name, its `ERROR_UNABLE_TO_MOVE_REPLACEMENT` result leaves the replaced file gone. That breaks the augmentation's rule that a write failing part way leaves the user's file as it was, and a backup name adds a recovery path of its own. New `sshepherd_platform::copy_file_access(from, to)` (crates/platform/src/backend/windows_file_access.rs, exported from crates/platform/src/lib.rs, declared in crates/platform/src/backend/mod.rs). It reads the DACL with `GetNamedSecurityInfoW`, frees the descriptor through the existing `LocalMemory`, and keeps it protected or not from `SE_DACL_PROTECTED`. It sets the DACL with `SetNamedSecurityInfoW`. `write` calls it when the target already existed, between writing the pending file and the rename. Any failure gives `ConfigWrite`, and the pending file is removed, as before. A new file still inherits the folder's permissions (D3). The owner isn't copied: setting another account as owner needs SeRestorePrivilege, which a standard user lacks, so the file ends up owned by the user who ran `config`. The new test `given_file_with_its_own_access_list_when_written_then_keeps_it` (crates/cli/src/tests/config_command.rs) failed before the fix and passes after. It compares `icacls` output before and after `write`. Docs: PLAN_win.md's `config` section gains a bullet saying an existing file keeps its permissions. PLAN.md's Crates table names `copy_file_access`. aug-PLAN_win_finish.md gains an entry for PLAN_win_finish.md:444.

- MATERIAL 6 — the per-crate test counts in PLAN.md and PLAN_win.md predate the tests added since, and Stages 5.2 and 5.3 require the counts `cargo test --workspace` reports.
  evidence: PLAN.md:868 and :1057, and PLAN_win.md:47, said 166 (core 46, cli 79, platform 41). PLAN_win_finish.md:594 and :600 require the counts `cargo test --workspace` reports. This is a plan requirement that names its own counting method, not one count argued against another, so I accepted it.
  fix: after every other correction, I copied the counts from the `test result:` lines `cargo test --workspace` printed inside `just confidence` for each crate's unit-test binary into PLAN.md:868, PLAN.md:1057 and PLAN_win.md:47.

DISPUTED:
- none

PARTIALLY_ACCEPTED:
- MATERIAL 3 — no test drives `config()` or `env()`. — Real: `config` and `env` read the home folder and the environment themselves, so no test called them. A `--dry-run` that wrote, or an unknown shell that started the agent, would have passed every test. Not real: that a test could catch `env` printing to standard output before its checks. A `println!` added early is invisible to any test of a return value, whatever the seam. Instead, the code now makes that impossible to do by accident: `env` prints only `env_report(...)?.print()`, its one line after the `?`. What I did: `config` now finds the folder and calls `config_in(backend, folder, dry_run)` (crates/cli/src/commands/config_command.rs). `env` reads `MSYSTEM` and `SSH_AUTH_SOCK` and calls `env_report(backend, arguments, msystem, auth_sock) -> CliResult<EnvOutput>` (crates/cli/src/commands/env_command.rs). What `--start` says is put at the front of `EnvOutput.messages`. `EnvOutput::print` (crates/cli/src/commands/env_output.rs) now prints the messages before the code, so the order on screen is what it was: `start`'s line, then the code. Only `--start` produces both messages and code. New tests in crates/cli/src/tests/config_command.rs, each on a temporary folder:
  - a missing block is added (the control)
  - `--dry-run` with no file writes nothing
  - `--dry-run` with a differing block leaves the file unchanged
  - nothing to add writes nothing
  - an up-to-date block in a read-only file succeeds unchanged, so no write was tried

  New tests in crates/cli/src/tests/env_command.rs:
  - an unknown shell with `--start` gives `UnknownShell` and not the fake's status error, so the shell is checked first
  - a start that fails gives an error, with no output to print
  - `--start` on a running agent puts its line in the messages and only the set line in the code

  I checked that these tests catch the regressions the finding names. I set `if dry_run` to `if dry_run && false`, and separately moved `--start` above the shell check. Three tests failed: both dry-run tests and the unknown-shell test. I restored both files from copies, and all tests passed again. PLAN_win.md's `config` and `env` "Verified" lines, and PLAN.md's "Tests that cover every OS", name the new tests.
- MATERIAL 4 — no test exercises the Windows side of `setup`. — Real: nothing tested `current_account` (crates/platform/src/backend/windows_setup.rs:139-190). Nothing tested the in-place checks inside `setup_changes` (crates/platform/src/backend/windows_backend.rs:208-223, before this pass). Both can be tested without changing the machine. Not real as a unit-test gap: which action `make_setup_change` runs (windows_backend.rs `make_setup_change`), and `allow_stop` returning early (`allow_stop`). Both act only on the live `ssh-agent` service. `WindowsBackend` calls `ServiceManager` and `SetServiceObjectSecurity` directly, with no seam. A unit test would have to enable this machine's service, make it start at boot, and rewrite its DACL. PLAN_win_finish.md:213 (D13) and :636 leave every behaviour that changes the service to the manual tests, which 15-setup holds. `allow_stop`'s check is `dacl_allows_stop`, which already has unit tests. If I'm wrong and a seam is wanted, the cost is a mock of the service manager in the platform crate. What I did: the in-place checks moved into the pure `setup_changes_for(start_type, dacl, account, full_sid) -> Vec<SetupChange>` (windows_backend.rs), which `setup_changes` calls after reading the service. New tests in crates/platform/src/tests/windows_backend.rs: a disabled service with the default DACL has no change in place; a manual one has only enabling in place; an automatic one whose DACL holds the user's `CCLCRPWP` ACE has every change in place. New test in crates/platform/src/tests/windows_setup.rs: `current_account` returns an `S-1-…` SID that `canonical_account` gives back unchanged. It only reads the test process's own token. PLAN_win.md's `setup` "Verified" and PLAN.md's "Tests that cover every OS" name them.
- MATERIAL 5 — `status` opens the service with QUERY_CONFIG, so outside an interactive or service logon it fails, and the docs say it needs no admin. — Real: on this machine `sc.exe sdshow ssh-agent` gives `D:(A;;CCLCSWRPWPDTLOCRRC;;;SY)(A;;CCDCLCSWRPWPDTLOCRSDRCWDWO;;;BA)(A;;CCLCSWLOCRRC;;;IU)(A;;CCLCSWLOCRRC;;;SU)(A;;RP;;;AU)`. Only IU and SU have `CC` and `LC`, and `WindowsBackend::status` (windows_backend.rs:98) asks for both. PLAN.md's "Admin needed for" row didn't list `status` or `start`, and PLAN_win.md's `status` section didn't say it, though its `start` section did (PLAN_win.md:89). Not real: the second remedy. Falling back to QUERY_STATUS alone doesn't help. The default DACL gives Authenticated Users only `RP` (start), not `LC` (query status), so a batch logon can't open the service with QUERY_STATUS either. And without the start type, `AgentStatus::Installed { startup }` can't be filled. The QUERY_CONFIG access also predates this diff: `git diff HEAD -- crates/platform/src/backend/windows_backend.rs` doesn't touch line 98. What I did: docs only. PLAN.md's "Admin needed for" Windows cell adds: `status`, `start` and `stop` need admin in a session outside the Interactive and Service groups, such as a scheduled task's, until `setup`. PLAN_win.md's `status` "On Windows" says which groups may read the service, and that elsewhere `status` fails with ``status needs administrator rights; run it again with --elevate`` until `setup` has given the user an ACE. The wording matches `Operation::Status`'s name, `status`, in crates/platform/src/operation.rs. I didn't change PLAN.md's `status` definition ("Admin: Not required"): PLAN_win_finish.md:604 says the definitions don't change. See NOTICED.

FILES_CHANGED:
- crates/cli/src/commands/command.rs
- crates/cli/src/commands/config_command.rs
- crates/cli/src/commands/env_command.rs
- crates/cli/src/commands/env_output.rs
- crates/cli/src/tests/command.rs
- crates/cli/src/tests/config_command.rs
- crates/cli/src/tests/env_command.rs
- crates/cli/src/tests/fake_backend.rs
- crates/platform/src/backend/mod.rs
- crates/platform/src/backend/windows_backend.rs
- crates/platform/src/backend/windows_file_access.rs (new)
- crates/platform/src/lib.rs
- crates/platform/src/tests/windows_backend.rs
- crates/platform/src/tests/windows_setup.rs
- PLAN.md
- PLAN_win.md
- aug-PLAN_win_finish.md

VALIDATION:
- `cargo test -p sshepherd own_access_list`, before the MATERIAL 2 fix: `error: test failed`, the new test failing with the inherited ACL shown above (the expected failure); exit status not captured
- `cargo fmt --all --check`, before `just confidence`: printed formatting differences in my new code only (env_command.rs, tests/command.rs, tests/env_command.rs, windows_file_access.rs); the shell's `${PIPESTATUS[0]}` reported 127, which I didn't investigate. `just confidence`'s `fmt` step then ran `cargo fmt` and rewrote them
- `cargo test -p sshepherd`, with `--dry-run` broken and `--start` moved before the shell check: `test result: FAILED`, with 3 failed: both dry-run tests and the unknown-shell test (the expected failure); exit status not captured. After restoring both files from copies: `test result: ok`, and `just confidence` below exits 0
- `just confidence` (fmt, check, clippy with `-D warnings`, `cargo test --workspace`, doc with `-D warnings`, build, release): exit 0
- `just check-cross`: exit 0
- `mdbook build docs/mdbook`: exit 0
- `git diff --check`: exit 0 (it printed only git's LF/CRLF notes)
- `git ls-files --others --exclude-standard | xargs -r rg -n '[ \t]+$'`: matched only lines in `.review/00{1,2,3}/diff.patch`, which aren't project files; with `.review/` filtered out, 0 lines
- `git diff -U0 -- crates | rg '^\+[^+]' | rg '<unwrap/expect/panic/as-cast pattern>'`: exit 1, no matches
- `git ls-files --others --exclude-standard -- crates | xargs -r rg -n '<same pattern>'`: no matches (0 lines; xargs exit 123 because each `rg` found nothing and exited 1)
- Not checked: `copy_file_access` on a file whose DACL is null, or on a file owned by another account; whether OpenSSH accepts a `config` that `write` replaced, which needs a live `ssh`; the `status` failure in a batch logon, which I took from the DACL and didn't run in a scheduled task.

NOTICED:
- PLAN.md:97-98, the `status` definition's "Admin: Not required", doesn't hold on Windows in a session outside the Interactive and Service groups, such as a scheduled task's batch logon. The default DACL gives such a session no right to read the service (see MATERIAL 5). The plan says the definitions don't change (PLAN_win_finish.md:604), so I left it. PLAN.md's rules say every difference from a definition is work in the OS plan. So either the definition needs the user's wording for this case, or PLAN_win.md's `status` section needs a "Gaps from the definition" part saying so, with its progress row marked "Partly". As it stands, the definition and PLAN_win.md's progress overview ("Built: Yes") say `status` meets a definition it doesn't meet in that session.
- docs/mdbook/src/manual-testing/16-config/ has no step that checks an existing `~/.ssh/config` keeps its access list when `config` updates it, such as `icacls $HOME\.ssh\config` before and after. That behaviour is now built and unit-tested, but never checked on a real `~/.ssh/config` with OpenSSH reading it afterwards.

BLOCKED:
- none
