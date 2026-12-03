PASS:
- 002

FINDINGS_ANSWERED:
- 5 of 5

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md: read
- PLAN_win.md: read
- .claude/skills/rust-standards/SKILL.md: read
- .claude/skills/mdbook-manual-tests/SKILL.md: read
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read
- PLAN_win_finish.md (the plan, not in the list but read in full): read
- aug-PLAN_win_finish.md (the existing augmentation): read

Edits made without stopping for a yes: PLAN_win_finish.md:22 says the user's approval of the plan "is the yes AGENTS.md asks for before each edit", and that it covers "every correction made afterwards to bring the work in line with this plan". This request also says "correct what you accept".

Worktree check: `git rev-parse --git-common-dir` prints `D:/git/sshepherd/.git`, because for a linked worktree it names the main repository's `.git`. `git rev-parse --git-dir` prints `D:/git/sshepherd/.git/worktrees/2026-12-02-sshepherd-win-finish`, and `git worktree list` shows this tree as a linked worktree on a detached HEAD.

The answers below were written to this file before any code changed. The `fix:` lines were added afterwards.

ACCEPTED:
- MATERIAL 1. windows_setup.rs:426: `ace_allows_stop` compares the ACE's SID field as text, but Windows writes some SIDs back as SDDL aliases (`LA`, `SY`).
  evidence:
    - `ace_allows_stop` compared with `sid.eq_ignore_ascii_case(account)` and nothing else.
    - On this machine, `RawSecurityDescriptor("D:(A;;CCLCRPWP;;;<machine SID>-500)").GetSddlForm(Access)` printed `D:(A;;CCLCRPWP;;;LA)`. The same call for `S-1-5-18` printed `D:(A;;CCLCRPWP;;;SY)`. The current user's SID came back unchanged.
    - `SecurityIdentifier("LA")` parsed to `<machine SID>-500`.
    - So for the built-in Administrator, the ACE `setup` adds is written back as `LA`, never matches, and is added again on every run.
  fix:
    - New `pub(crate) fn full_sid(sid) -> Option<String>` in crates/platform/src/backend/windows_setup.rs. It is `canonical_account(sid).ok()`, so `ConvertStringSidToSidW` resolves the alias and `ConvertSidToStringSidW` writes the full SID.
    - `dacl_allows_stop` takes a third argument, `full_sid: impl Fn(&str) -> Option<String>`. An ACE names the account when its SID equals it ignoring case, or when `full_sid` turns it into the account. Windows is asked only for allow ACEs whose text doesn't already match.
    - The function stays pure. `WindowsBackend::setup_changes` and `allow_stop` (crates/platform/src/backend/windows_backend.rs) pass `full_sid`.
  Tests, in crates/platform/src/tests/windows_setup.rs:
    - an `LA` ACE matches the user through a stand-in resolver
    - with the real `full_sid`, the default DACL's `SY` ACE lets `S-1-5-18` stop
    - `full_sid("SY")` is `S-1-5-18`
  How I checked the tests catch the defect: I made the alias branch always false. The first two tests failed, and the file was restored (`cmp` identical).
  Not checked: `setup` run live as the built-in Administrator.

- MATERIAL 2. windows_setup.rs:322: `dacl_allows_stop` counts any allow ACE that grants `WP`, so `(A;;LCRPWP;;;<SID>)` satisfies it and `CC` is never added.
  evidence:
    - `rights_allow_stop` returned true for any `WP` or `GA` code, or a mask with `SERVICE_STOP` or `GENERIC_ALL`.
    - `stop` (crates/cli/src/commands/command.rs) reads `backend.status()` first, and `WindowsBackend::status` opens the service with `QUERY_STATUS | QUERY_CONFIG`.
    - So outside the Interactive group, an ACE with `WP` but no `CC` is "already in place", yet `stop` fails at the status read.
    - This holds for any such ACE for the user, not only one an earlier build added.
  fix:
    - The change now counts as in place only when the rights of the user's allow ACEs, combined as Windows combines them, hold `SERVICE_STOP`, `SERVICE_QUERY_STATUS` and `SERVICE_QUERY_CONFIG`, or hold `GENERIC_ALL`.
    - `RIGHT_CODES` maps `CC`, `LC`, `WP` and `GA` to their bits. `STOP_RIGHTS` names the three needed rights. `rights_mask` turns codes or a hex mask into a mask, and `rights_allowed` replaces `ace_allows_stop`.
    - Codes are still split two at a time, never searched as a substring.
    - I chose combining over requiring one ACE with all three, because Windows grants the union of allow ACEs. A user whose `WP` and `CCLC` sit in separate ACEs can stop, and `setup` shouldn't add another ACE for them.
  Tests changed (crates/platform/src/tests/windows_setup.rs):
    - The hex test is now `0x25` and `0x10000000` allow stop, and `0x20` and `0x10` don't.
    - The other-case, deny and split-codes tests now use rights that include `CC` and `LC`, so each still tests its own point rather than failing on a missing `CC`.
  Tests added:
    - `LCRPWP` doesn't allow stop
    - `WP` in one ACE and `CCLC` in another together do
  How I checked: with the old rule put back (`SERVICE_STOP` or `GENERIC_ALL` alone), the `LCRPWP` test and the hex test failed. The file was restored (`cmp` identical).
  The plan's in-place rule, its D11 check, the `dacl_allows_stop` signature and its hex test differ from this, so aug-PLAN_win_finish.md gains entries for PLAN_win_finish.md lines 177, 187, 188, 189, 314 and 360. PLAN_win.md's `setup` table (in-place column), its "Whether stop is allowed" bullets and its Verified line now describe the new rule.
  Not checked: `stop` run live from a session outside the Interactive group.

- MATERIAL 3. PLAN_win.md:89 says Authenticated Users can start the agent without admin, but `start_agent` reads the status first, which needs QUERY_CONFIG.
  evidence:
    - `start_agent` (command.rs:394) calls `installed(backend.status()?)` before `backend.start()`.
    - The default DACL (fixture `DEFAULT_DACL`) gives AU only `RP`, and gives IU and SU `CCLCSWLOCRRC`.
    - `WindowsBackend::start` itself opens with `START | QUERY_STATUS` (windows_backend.rs:111), and AU has no `LC` either. So making `start` skip the status read would still not work.
  fix: I chose the first remedy, qualifying the statement. The second would need a `start` that opens the service with `START` alone and can't wait for it, which is a redesign. PLAN_win.md:89 now says:
    - in an interactive session `start` needs no admin
    - a session outside the Interactive and Service groups, such as a scheduled task's batch logon, can't read the status, so `start` there fails with ``status needs administrator rights; run it again with --elevate``
    - this lasts until `setup` gives the user an ACE of their own, which grants `CC`, `LC` and `RP`
  The wording comes from `NeedsElevation`'s format in crates/cli/src/error/mod.rs:369 and `STATUS_NAME` in crates/platform/src/operation.rs. README_win.md makes no such claim, so it's unchanged.
  Not checked: that an SSH logon lacks the Interactive group, which is why the text names only a batch logon. No non-interactive session was run.

- MATERIAL 5. windows_backend.rs:253: both `wait_for_pipe` tests pass `Duration::ZERO`, so nothing tests that the wait retries.
  evidence: crates/platform/src/tests/windows_backend.rs, the two `wait_for_pipe` tests, each with `Duration::ZERO`.
  fix: a new test, `given_path_that_appears_while_waiting_when_waited_for_then_there` (crates/platform/src/tests/windows_backend.rs).
    - A thread creates a file in a `tempfile` folder 300 ms after the wait starts, and the wait's limit is 5 s.
    - `wait_for_pipe` opens any path, so the late file stands in for the pipe.
    - `tempfile` is now a dev-dependency of `sshepherd-platform` (crates/platform/Cargo.toml). It was already in `[workspace.dependencies]` and in PLAN.md's dependency table. Cargo.lock gained the one line for it.
  How I checked: I made the wait give up after its first try (`if true` in place of the limit check). The new test failed, the others passed, and the file was restored (`cmp` identical).
  Not covered: a real named pipe appearing, and a busy pipe.

DISPUTED:
- none

PARTIALLY_ACCEPTED:
- MATERIAL 4. config_command.rs:137: the failure path of `write` and its link-following branch have no test.
  What was real: neither had a test.
  What I did: added `given_file_that_cannot_be_replaced_when_written_then_config_write_and_file_as_it_was` (crates/cli/src/tests/config_command.rs).
    - The target is made read-only. On this machine `fs::rename` onto a read-only file fails with os error 5, checked first in a scratch crate.
    - The test asserts `ConfigWrite` with the user's path, the file's contents unchanged, and nothing else left in the folder.
    - A helper, `file_names`, now serves this test and the existing one.
    - Removing the read-only file is no problem for the temp folder: in a scratch crate, `fs::remove_dir_all` removed a folder holding one.
    - With the cleanup line in `write` removed, the new test failed. The file was restored (`cmp` identical).
  What was not done, and why:
    - The link branch has no test. Creating a file symlink here fails with os error 1314 ("A required privilege is not held by the client"), checked in the scratch crate. A test would fail on any machine without Developer Mode or the symlink privilege, or would have to pass silently there.
    - The finding's other regression, "reverting to writing the target directly", is still not caught. I tried it: with `write_whole` and `fs::rename` replaced by `fs::write(&target, contents)`, all three `write` tests passed, because writing a read-only file directly also fails before truncating it. Only a failure part way through a write, such as a full disk, tells the two apart, and no unit test here can make that happen.

FILES_CHANGED:
- crates/platform/src/backend/windows_setup.rs
- crates/platform/src/backend/windows_backend.rs
- crates/platform/src/tests/windows_setup.rs
- crates/platform/src/tests/windows_backend.rs
- crates/platform/Cargo.toml
- Cargo.lock
- crates/cli/src/tests/config_command.rs
- PLAN_win.md
- aug-PLAN_win_finish.md
- (plus whatever `cargo fmt`, run by `just confidence`, rewrote among the files above. It reformatted the new test's signature in crates/platform/src/tests/windows_backend.rs. `cargo fmt --all --check` exits 0 afterwards)

VALIDATION:
- `just confidence` runs cargo fmt, cargo check, `cargo clippy --workspace --all-targets --no-deps -- -D warnings`, `cargo test --workspace`, `RUSTDOCFLAGS=-D warnings cargo doc --workspace --no-deps`, cargo build and cargo build --release. It exited 0, on the final tree.
- `cargo fmt --all --check`: exit 0
- `just check-cross` (`cargo check --workspace --all-targets` for x86_64-unknown-linux-gnu, aarch64-unknown-linux-gnu and aarch64-apple-darwin): exit 0
- `mdbook build docs/mdbook`: exit 0
- `git diff --check`: exit 0. It printed only git's "LF will be replaced by CRLF" notices.
- `git ls-files --others --exclude-standard | grep -v '^\.review/' | xargs -r rg -n '[ \t]+$'`: exit 123, with no output. `xargs` returns 123 when an `rg` run finds no match (exit 1), and no error was printed.
- `rg -n '[ \t]+$' aug-PLAN_win_finish.md .review/002/response.md`: exit 1, no matches
- `git diff -U0 -- crates | rg '^\+[^+]' | rg 'unwrap\(|expect\(|panic!\(|\bas (u|i)(8|16|32|64|128|size)\b|\bas f(32|64)\b'`: exit 1, no matches
- `git ls-files --others --exclude-standard -- crates | xargs -r rg -n '<same pattern>'`: exit 123, no output, for the same reason as above
- Targeted runs before the full set:
  - `cargo test -p sshepherd-platform --lib windows_setup`: exit 0
  - `cargo test -p sshepherd-platform --lib wait`: exit 0
  - `cargo test -p sshepherd --bin sshepherd written`: exit 0
- Mutation runs, each meant to fail and each followed by restoring the file, checked with `cmp`. Each command exited non-zero with the failures named above:
  - text-only SID match: 2 tests failed
  - stop right alone: 2 tests failed
  - no retry in `wait_for_pipe`: 1 test failed
  - no cleanup in `write`: 1 test failed
- The direct-write mutation of `write` passed every test, as reported under PARTIALLY_ACCEPTED.
- Not run:
  - any manual-test page, setup doc or teardown doc
  - `sshepherd setup`, `start`, `stop` or `status` live
  - any session outside the Interactive group

NOTICED:
- `status` has the same cause as MATERIAL 3. `WindowsBackend::status` opens the service with `QUERY_STATUS | QUERY_CONFIG` (crates/platform/src/backend/windows_backend.rs:98), and the default DACL grants those to IU and SU but not to AU.
  - So `sshepherd status`, `start` and `stop` from a session outside the Interactive and Service groups fail with ``status needs administrator rights; run it again with --elevate`` on a machine `setup` hasn't touched.
  - PLAN.md's "How the platforms differ" table, row "Admin needed for", Windows column, says only `stop` (until `setup`), `enable`, `disable` and `autostart`. PLAN.md's `status` definition says "Admin: Not required".
  - PLAN_win.md's `status` section doesn't mention it.
  - It matters to anyone running sshepherd from a scheduled task, a service-less batch logon, or any other non-interactive session. They would get a needs-admin error that the docs say can't happen.
  - Either the docs should say which sessions need `setup` first, or `status` should fall back to `QUERY_STATUS` alone when `QUERY_CONFIG` is refused.
- The per-crate unit test counts in PLAN.md (the paragraph after "Every feature on every OS", and "Tests that cover every OS") and PLAN_win.md's progress paragraph predate the tests added since. PLAN_win_finish.md Stage 5.2 and 5.3 require them to be the counts `cargo test --workspace` reports for each crate's library tests.

BLOCKED:
- none
