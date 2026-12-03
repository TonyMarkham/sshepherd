PASS:
- 004

FINDINGS_ANSWERED:
- 4 of 4

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md: read
- PLAN_win.md: read
- .claude/skills/rust-standards/SKILL.md: read
- .claude/skills/mdbook-manual-tests/SKILL.md: read
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read
- PLAN_win_finish.md (the plan) and aug-PLAN_win_finish.md: read

ACCEPTED:
- MATERIAL 2. crates/cli/src/commands/setup_command.rs:49-77 and crates/cli/src/main.rs:70 — no test covers `setup` printing the `will change:` / `already in place:` list only when not relaunched (D9), or main setting `relaunched` from `--attach-console`.
  evidence: `setup` printed the list with `println!` inline, behind `if !invocation.relaunched` (setup_command.rs:58-68 before this pass); no test reached that branch. The tests in crates/cli/src/tests/setup_command.rs covered `setup_step`, `make_changes`, `relaunch_arguments` and `setup_change_words` only. `relaunched: cli.attach_console.is_some()` was built inline in main.rs `run` (lines 68-71), and no test parsed a command line into an `Invocation`.
  fix: the list lines now come from `change_lines(changes, invocation)` in crates/cli/src/commands/setup_command.rs, which `setup` prints; it gives none for the relaunched copy. `Cli::invocation` in crates/cli/src/cli.rs builds the `Invocation`, and crates/cli/src/main.rs passes `cli.invocation()` to `Command::run`. New tests: crates/cli/src/tests/setup_command.rs (`given_copy_not_relaunched_when_changes_listed_then_one_line_each_in_order`, `given_relaunched_copy_when_changes_listed_then_no_lines`) and crates/cli/src/tests/cli.rs (with and without `--attach-console`). Checked that they would fail on a regression: flipping `is_some()` to `is_none()` in `Cli::invocation` and the `relaunched` test in `change_lines` made exactly these 4 tests fail (`cargo test -p sshepherd`: "4 failed"), then both files were restored from copies and the tests passed again.

- MATERIAL 3. PLAN.md:97-98 and PLAN_win.md's `status` section and progress overview — the `status` definition says "Admin: Not required" and PLAN_win.md marks `status` built, but on Windows `status` fails with "needs administrator rights" in a session outside the Interactive and Service groups.
  evidence: PLAN_win.md:70 (added in this diff; not in `git show HEAD:PLAN_win.md`) says `status` fails with the needs-admin message in such a session until `setup` has run. PLAN.md:97-98 says "Admin: Not required" with no exception, unlike `start` and `stop` ("Only where the OS requires it"). PLAN_win.md:51 requires every difference to be listed under "Gaps from the definition"; the `status` section had none, its row said "Yes", and PLAN.md:846 said "Built, run live". PLAN_win.md's order of work also said detection "closed `status`'s last gap", which is untrue once this gap is listed.
  fix: the first remedy, since PLAN_win_finish.md:604 keeps the definitions as they are. PLAN_win.md: the `status` section gains "Gaps from the definition" naming the admin gap, its Progress starts by closing it (once the definition words that session's case, since no code can read the status there without the right), its progress row reads "Partly" with "Close its gap, then run live on a stopped and a disabled agent", and the order of work now says detection "closed `status`'s gap in listing other agents". PLAN.md: the `status` row reads "Partly built, run live". PLAN.md's definitions are unchanged.

PARTIALLY_ACCEPTED:
- MATERIAL 1. crates/cli/src/commands/command.rs:250-281 — no test calls `sudo_env` or the `Command::run` arms for `Setup`, `Config`, `Env` and `SudoEnv`; the only `NotBuiltHere` test is `#[cfg(not(windows))]` and no gate runs it.
  — real: no test called `Command::run` at all (crates/cli/src/tests/command.rs tested `next_step`, `agent_name`, `ssh_note`, `start_report` and `relaunches_itself` only), nor `sudo_env`, whose line was printed inline. `just check-cross` runs `cargo check`, not `cargo test`, so crates/cli/src/tests/error.rs:265-278 is compiled for Linux and macOS but never run.
  — fix: `sudo_env` now prints `sudo_env_line(install, dry_run)` (crates/cli/src/commands/command.rs), which gives the line on Windows and `NotBuiltHere` elsewhere. `FakeBackend` (crates/cli/src/tests/fake_backend.rs) gains a `setup_changes` answer. New Windows tests in crates/cli/src/tests/command.rs: `sudo_env_line` gives the not-needed line for all four combinations of `--install` and `--dry-run`; `Command::run` gives `ExitCode::SUCCESS` for `sudo-env` against a backend that fails every call; `Command::run` gives `ExitCode::SUCCESS` for `setup` with every change in place, makes nothing, and could only have reached `setup`, because the fake fails `status`; `Command::run` gives `UnknownShell` for `env --shell ksh`, which only `env` raises.
  — not done: the `Config` arm. `config` (crates/cli/src/commands/config_command.rs:64-71) reads the real `~/.ssh/config` of whoever runs the tests, through `KeyFileScan::default_directory()`, so a unit test of that arm would depend on, and read, the tester's own file. What `config` does once it has the folder is `config_in`, already tested on a temporary folder. Also not done: running the `NotBuiltHere` test, which needs a Linux or macOS machine; this Windows tree can only compile it (`just check-cross`, exit 0).

- MATERIAL 4. docs/mdbook/src/manual-testing/16-config/ — no step checks that an existing `~/.ssh/config` keeps its access list when `config` updates it, or that OpenSSH still reads the file afterwards.
  — not real: "OpenSSH still reads the file afterwards". S61 (common/setup/S61-test-ssh-config.md step 5) and S63 (step 4) put an existing test file in place, so `config` in tests 03 and 05 replaces an existing file through `write` (config_command.rs:157-183), `copy_file_access` included. 03-add-the-block.md step 4 and 05-update-a-changed-block.md step 3 then run `ssh.exe -G sshepherd.invalid` and expect `identityagent //./pipe/openssh-ssh-agent`, which `ssh` prints only after reading the replaced file.
  — real: no step looked at the access list. Comparing it in test 03 would not catch a regression: S61 writes the test file with `Set-Content`, so it has the folder's inherited list, which is what a new file gets anyway, with or without `copy_file_access`.
  — fix: new test docs/mdbook/src/manual-testing/16-config/06-keep-the-file-access-list.md with a new setup doc common/setup/S65-test-ssh-config-with-a-narrowed-access-list.md. S65 does S61's steps, then narrows the test file with `icacls /inheritance:r /grant:r` to the user's SID and SYSTEM, so its list differs from what a new file would inherit. Test 06 sets `SSH_AUTH_SOCK` to the unserved pipe, notes the protection flag and access rules, runs `sshepherd config`, checks the same rules afterwards (`True`), and checks `ssh -G` still reads the file. Teardown is T56, which moves the backup back over the test file. Every expected result is `__unverified__` or an `[!EXPECTED]` callout; nothing was run. Links updated: SUMMARY.md, 16-config/README.md (purpose and table), 05's Next card (now to 06; 06's leads to 17. Env), common/setup/README.md (S65 row), common/teardown/README.md (T56 used-by). The plan's list of `16-config` tests and its CLI test list are corrected in aug-PLAN_win_finish.md.

DISPUTED:
- none

FILES_CHANGED:
- crates/cli/src/cli.rs
- crates/cli/src/main.rs
- crates/cli/src/commands/command.rs
- crates/cli/src/commands/setup_command.rs
- crates/cli/src/tests/cli.rs (new)
- crates/cli/src/tests/command.rs
- crates/cli/src/tests/fake_backend.rs
- crates/cli/src/tests/mod.rs
- crates/cli/src/tests/setup_command.rs
- PLAN.md
- PLAN_win.md
- aug-PLAN_win_finish.md
- docs/mdbook/src/SUMMARY.md
- docs/mdbook/src/manual-testing/16-config/README.md
- docs/mdbook/src/manual-testing/16-config/05-update-a-changed-block.md
- docs/mdbook/src/manual-testing/16-config/06-keep-the-file-access-list.md (new)
- docs/mdbook/src/manual-testing/common/setup/README.md
- docs/mdbook/src/manual-testing/common/setup/S65-test-ssh-config-with-a-narrowed-access-list.md (new)
- docs/mdbook/src/manual-testing/common/teardown/README.md

  PLAN.md and PLAN_win.md also had their test counts and test descriptions updated, because the new tests made them untrue: the counts now match `cargo test --workspace` (core 49, cli 118, platform 53), the `sudo-env` row no longer says "No unit test", and the `setup` row and section and PLAN.md's "Tests that cover every OS" name the new tests.

VALIDATION:
- `cargo fmt --all` then `cargo clippy --workspace --all-targets --no-deps -- -D warnings`: exit 0
- `just confidence` (fmt, check, clippy, test, doc, build, release): exit 0
- `just check-cross`: exit 0
- `mdbook build docs/mdbook`: exit 0
- `git diff --check`: exit 0
- `cargo fmt --all --check`: exit 0
- `git ls-files --others --exclude-standard | xargs -r rg -n '[ \t]+$'`: exit 0, with hits only in `.review/001`–`004/diff.patch` (diff context lines)
- the same with `.review/` filtered out (`| grep -v '^\.review/'`): exit 123, no output (rg found nothing)
- `git diff -U0 -- crates | rg '^\+[^+]' | rg 'unwrap\(|expect\(|panic!\(|\bas (u|i)(8|16|32|64|128|size)\b|\bas f(32|64)\b'`: exit 1, no output
- `git ls-files --others --exclude-standard -- crates | xargs -r rg -n '<same pattern>'`: exit 123, no output
- mutation check for MATERIAL 2: with `Cli::invocation` and `change_lines` deliberately inverted, `cargo test -p sshepherd` reported 4 failed, the four new tests; files restored afterwards
- not checked: the new manual test and setup doc were not run (they change `~/.ssh/config`); the `NotBuiltHere` tests were compiled for Linux and macOS but not run

NOTICED:
- PLAN_win_finish.md:619-623's whitespace check, `git ls-files --others --exclude-standard | xargs -r rg -n '[ \t]+$'`, fails on this worktree because the untracked `.review/*/diff.patch` files hold diff context lines that are a single space. The project's own files are clean (checked with `.review/` filtered out). Whoever runs the plan's final verification here sees hundreds of hits that aren't defects; the check needs `.review/` left out, or that folder ignored.

BLOCKED:
- none
