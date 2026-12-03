PASS:
- 001

FINDINGS_ANSWERED:
- 8 of 8

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md: read
- PLAN_win.md: read
- .claude/skills/rust-standards/SKILL.md: read
- .claude/skills/mdbook-manual-tests/SKILL.md: read
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read
- PLAN_win_finish.md (the plan, not in the list but read in full): read

Edits made without stopping for a yes: PLAN_win_finish.md:22 says the user's approval of the plan "is the yes AGENTS.md asks for before each edit", and covers "every correction made afterwards to bring the work in line with this plan".

Worktree check: `git rev-parse --git-common-dir` prints `D:/git/sshepherd/.git`, because for a linked worktree it names the main repository's `.git`. `git rev-parse --git-dir` prints `D:/git/sshepherd/.git/worktrees/2026-12-02-sshepherd-win-finish`, and `git worktree list` shows this tree as a linked worktree on a detached HEAD, so it is the disposable one.

ACCEPTED:
- MATERIAL 1. config_command.rs:131-132: `config` rewrites `~/.ssh/config` with `fs::write`, which truncates in place, with no temp-file-and-rename and no backup.
  evidence: `fs::write` opens with create+truncate. A failure after the open leaves the file cut short.
  fix: `write` (crates/cli/src/commands/config_command.rs) now writes to `<file>.sshepherd-new` beside the target, calls `sync_all`, then `fs::rename`s it over the target. On any failure it removes the pending file and returns `ConfigWrite` for the user's path. When the path is a link, `fs::canonicalize` resolves it, so the target is replaced and the link stays. A missing file (NotFound) is written at the path given. I chose temp-and-rename over a backup because a backup leaves a file behind, and a second run writes over the first backup.
  Two new tests in crates/cli/src/tests/config_command.rs: an existing file ends with only the new text and nothing left beside it, and a missing file is created. Neither test can make a write fail part way, so a regression back to `fs::write` would still pass them. That limit stands.
  Residual: the renamed file carries the security descriptor it inherits from the folder. Explicit permissions set by hand on an existing `config` are not carried over. PLAN_win.md:415 and D3 already say a new file inherits the `.ssh` folder's permissions.
  The plan's write step is recorded in aug-PLAN_win_finish.md (line 444 entry).

- MATERIAL 2. config_command.rs:24-26: the doc comment on `UP_TO_DATE_PREFIX` says the path comes first, but :77 prints the prefix before the path.
  evidence: the old comment said "after the file's path. The path comes first in the message", while :77 is `println!("{UP_TO_DATE_PREFIX} {} {UP_TO_DATE_SUFFIX}", path.display())`.
  fix: the comment now reads "What `config` says, before the file's path, when the file's block is already as it should be." (crates/cli/src/commands/config_command.rs).

- MATERIAL 3. managed_block.rs: `find` doesn't skip a UTF-8 BOM but `apply_to` does.
  evidence: `find` passed `text` straight to `locate`, and `is_marker` trims only spaces, so "\u{feff}# sshepherd: start of managed block" is not a marker. `apply_to` stripped the mark first.
  fix: a new private `split_byte_order_mark` in crates/core/src/ssh_config/managed_block.rs is used by both `find` and `apply_to`, and `find`'s doc says so.
  New tests:
    - crates/core/src/tests/managed_block.rs: a block right after a BOM is found; an unterminated block after a BOM gives `ManagedBlockUnterminated` from `find`; a BOM text with no block gets the block after the mark.
    - crates/cli/src/tests/config_command.rs: a current block after a BOM is `UpToDate`; an unterminated one after a BOM is `ConfigBlockUnterminated`.
  How I checked the tests catch the defect: I put the old `find` body back, ran `cargo test --workspace byte_order_mark`, and both CLI BOM tests failed. Then I restored the file (`cmp` identical) and they passed. The core BOM tests didn't run in that experiment, because cargo stopped at the first failing crate.

- MATERIAL 4. windows_setup.rs:114-118 and PLAN_win.md:211: they say `LC`/`RP` let stop work outside the Interactive group, but `stop` first calls `status`, which needs QUERY_CONFIG (`CC`).
  evidence: windows_backend.rs:98 `status` opens with `QUERY_STATUS | QUERY_CONFIG`; command.rs `stop` calls `installed(backend.status()?)` first; `STOP_ACE_RIGHTS` was `"LCRPWP"`.
  fix: I chose the first remedy, adding `CC`. The plan states the purpose of the extra rights (stop outside the Interactive group), and `CC` is what achieves it. `CC` is query-config, which IU already hold under the default descriptor.
  The constant is now `"CCLCRPWP"`, in the order Windows writes rights back (`sc.exe sdshow` shows `CCLCSWRPWP…`), and its doc comment gives the real reason (crates/platform/src/backend/windows_setup.rs). Files changed to match:
    - the test fixture `USER_STOP_ACE` (crates/platform/src/tests/windows_setup.rs)
    - the `-like` checks in docs/mdbook/src/manual-testing/15-setup/03-make-each-change.md:67 and docs/mdbook/src/manual-testing/common/setup/S60-recorded-service-settings-and-setup-done.md:144
    - PLAN_win.md:211
    - aug-PLAN_win_finish.md, with entries for the plan's lines 177, 193 and 199
  Not checked: that `stop` actually works from a session outside the Interactive group. No such session was run. `sc.exe sdshow` showing the new ACE as `CCLCRPWP` is inferred from the default descriptor's ordering, not observed.

- MATERIAL 5. setup_command.rs:105-119: `relaunch_arguments` and the placement of its output before `--attach-console` are not called by any test.
  evidence: `relaunch_arguments` was private. `relaunch_elevated` built its list inline (windows_elevation.rs:92-97). command_line.rs:99 tested a hand-written array.
  fix:
    - `relaunch_arguments` is now `pub(crate)`.
    - The argument assembly moved into a pure `elevated_arguments(own, extra, parent)` in crates/cli/src/elevation/command_line.rs, with `LONG_FLAG_PREFIX` moved there from windows_elevation.rs. `relaunch_elevated` calls it.
  Tests:
    - crates/cli/src/tests/setup_command.rs: with no `--account`, the result is `["--account", <AllowStop's SID>]`; with one, it's empty.
    - crates/cli/src/tests/command_line.rs: `extra` comes after the arguments sshepherd was started with and before `--attach-console <pid>`. The hand-written test at :99 is replaced by one that builds setup's relaunch through `relaunch_arguments` and `elevated_arguments`, then quotes it, and expects `setup --elevate --account S-1-5-21-1-2-3-1001 --attach-console 4242`.

- MATERIAL 6. No test drives setup's decision flow, main.rs's setup bypass, `ssh_note`'s polarity or `wait_for_pipe`.
  evidence: confirmed by reading crates/cli/src/tests/setup_command.rs (word test only), crates/cli/src/tests/command.rs and crates/platform/src/tests/windows_backend.rs. `setup` called `is_elevated`/`relaunch_elevated` directly, so testing it as it was could raise a real UAC prompt on a regression.
  fix:
    - New enum `SetupStep` (AllInPlace, DryRun, Relaunch, MakeChanges) in crates/cli/src/commands/setup_step.rs, declared `#[cfg(windows)]` in commands/mod.rs.
    - `setup_step(changes, dry_run, invocation, is_elevated: impl FnOnce)` decides the branch and asks `is_elevated` only after the all-in-place and dry-run checks. It returns `NeedsElevation` without `--elevate`.
    - `make_changes(backend, changes)` holds the loop.
    - `setup` prints the list as before, then matches on the step. The printed lines and exit codes are unchanged.
    - `main` now asks `Command::relaunches_itself()` (crates/cli/src/commands/command.rs), and main.rs no longer imports `Command`.
    - `wait_for_pipe(path, limit)` is `pub(crate)` and takes its path and limit; `start` passes `PIPE_PATH` and `PIPE_WAIT_LIMIT` (crates/platform/src/backend/windows_backend.rs).
    - A test-only `FakeBackend` (crates/cli/src/tests/fake_backend.rs): it answers `ssh_finds_agent` from a field, records `make_setup_change` calls, fails on one chosen change, and fails everything else.
  Tests:
    - crates/cli/src/tests/setup_command.rs: relaunched copy gives MakeChanges without asking elevation; all in place with `--elevate` gives AllInPlace without asking; `--dry-run --elevate` gives DryRun without asking; not elevated without `--elevate` gives `NeedsElevation`; not elevated with `--elevate` gives Relaunch; already elevated gives MakeChanges. Changes in place are skipped and the rest are made in order. A failing change stops the loop there, with `SetupStopped` naming it, and the next change is not tried. "Without asking" is checked by an `is_elevated` closure that returns an error.
    - crates/cli/src/tests/command.rs: `ssh_note` gives the note for `Ok(false)` and none for `Ok(true)` or an error; `relaunches_itself` is true for Setup and false for Status, Start, Stop and Config.
    - crates/platform/src/tests/windows_backend.rs: a pipe nobody serves gives false with a zero limit; an existing path that can't be opened for writing (the running test program) gives true.
  Not covered: that main.rs calls `relaunches_itself` (removing the call from main would pass); a busy pipe specifically; `wait_for_pipe` retrying until a pipe appears; the printed `will change:`/`already in place:` lines.

- MATERIAL 7. 02-command-line/01-help-lists-the-commands.md:21-38, :52-69: the captured `--help` output lacks `setup`, `config`, `env` and `sudo-env`.
  evidence: both blocks are `text expected-result` with no `__unverified__` class, so they were captured. command.rs declares Setup, Config, Env and SudoEnv after Keys. conventions.md says "Captured output is never replaced, and never given the class again".
  fix: I left both captured blocks as they are. Before each one I put a `[!WARNING]`, which conventions.md allows "for what to do when it fails or differs". It says the output was captured before those four commands were added, and that the tester's output also has a line for each of them, in that order, between `keys` and `help`, with every other line matching.
  How I checked "every other line matches", by reading, not by running the step: `git diff` shows crates/cli/src/cli.rs and the doc comments of the commands already listed unchanged. The longest command name is still `autostart`, 9 characters against `sudo-env`'s 8, so the description column doesn't move.
  Not checked: the exact text of the four new lines.

- MATERIAL 8. README_win.md:67: says `keys add-new` asks for the passphrase twice, but there are three prompts.
  evidence: README_win.md:67 read "It asks for a passphrase twice: once while making the key, and once while adding it." `ssh-keygen` asks for the passphrase and then for it again; `ssh-add` asks once more.
  fix: README_win.md:67 now reads "It asks for the passphrase three times: `ssh-keygen` asks for it, then asks you to type it again, while making the key, and `ssh-add` asks for it once more while adding it."

DISPUTED:
- none

PARTIALLY_ACCEPTED:
- none

FILES_CHANGED:
- crates/cli/src/commands/config_command.rs
- crates/cli/src/tests/config_command.rs
- crates/core/src/ssh_config/managed_block.rs
- crates/core/src/tests/managed_block.rs
- crates/platform/src/backend/windows_setup.rs
- crates/platform/src/tests/windows_setup.rs
- docs/mdbook/src/manual-testing/15-setup/03-make-each-change.md
- docs/mdbook/src/manual-testing/common/setup/S60-recorded-service-settings-and-setup-done.md
- PLAN_win.md
- aug-PLAN_win_finish.md (new)
- crates/cli/src/commands/setup_step.rs (new)
- crates/cli/src/commands/mod.rs
- crates/cli/src/commands/setup_command.rs
- crates/cli/src/commands/command.rs
- crates/cli/src/main.rs
- crates/cli/src/elevation/command_line.rs
- crates/cli/src/elevation/windows_elevation.rs
- crates/platform/src/backend/windows_backend.rs
- crates/cli/src/tests/fake_backend.rs (new)
- crates/cli/src/tests/mod.rs
- crates/cli/src/tests/setup_command.rs
- crates/cli/src/tests/command.rs
- crates/cli/src/tests/command_line.rs
- crates/platform/src/tests/windows_backend.rs
- docs/mdbook/src/manual-testing/02-command-line/01-help-lists-the-commands.md
- README_win.md
- (plus whatever `cargo fmt`, run by `just confidence`, rewrote among the files above; `cargo fmt --all --check` exits 0 afterwards)

VALIDATION:
- `just confidence` (cargo fmt, cargo check, cargo clippy --workspace --all-targets --no-deps -- -D warnings, cargo test --workspace, RUSTDOCFLAGS=-D warnings cargo doc --workspace --no-deps, cargo build, cargo build --release): exit 0, run twice after all corrections, the second time on the final tree
- `cargo fmt --all --check`: exit 0
- `just check-cross` (cargo check --workspace --all-targets for x86_64-unknown-linux-gnu, aarch64-unknown-linux-gnu, aarch64-apple-darwin): exit 0
- `mdbook build docs/mdbook`: exit 0
- `git diff --check`: exit 0 (it printed only git's "LF will be replaced by CRLF" notices)
- trailing whitespace in untracked files, `.review/` excluded: `rg --crlf -n '[ \t]+$' <files>`: exit 1, no matches. Including `.review/`, the only hits are context lines in .review/001/diff.patch, which is the review's own artifact and not edited.
- `git diff -U0 -- crates | rg '^\+[^+]' | rg 'unwrap\(|expect\(|panic!\(|\bas (u|i)(8|16|32|64|128|size)\b|\bas f(32|64)\b'`: exit 1, no matches
- the same pattern over untracked files under crates (`rg -n … <files>`): exit 1, no matches
- a failed run along the way: the first version of the `wait_for_pipe` "exists" test opened `env::temp_dir()`, which came back "not found", and failed (`cargo test --workspace`, 1 failed). The fixture was switched to `env::current_exe()`, and that test now passes.
- not run: any manual-test page, setup or teardown doc; `sshepherd --help`; `sshepherd setup`/`stop` live.

NOTICED:
- `dacl_allows_stop` (crates/platform/src/backend/windows_setup.rs) counts any allow ACE with `WP` as in place. On a machine where an earlier build of `setup` added `(A;;LCRPWP;;;<SID>)`, `setup` now reports "already in place" and never adds `CC`, so `stop` from outside the Interactive group still fails there with "status needs administrator rights". It matters only for machines that ran the earlier build, such as the development machine if 15-setup was run on it. A fix would treat the change as in place only when the user's allow ACEs grant both `WP` and `CC`. That would also change PLAN_win.md's "In place when" wording for this change.
- `start` from outside the Interactive group, on a machine `setup` hasn't touched, has the same cause: `start_agent` calls `status` first, and the default descriptor gives AU only `RP`, not `CC`/`LC`. So `start` from an SSH-server or batch logon says "status needs administrator rights", although PLAN_win.md:89 says "Authenticated Users have start rights, so no admin is needed". The PLAN_win.md statement needs qualifying to interactive sessions, or `start` needs to stop depending on QUERY_CONFIG.

BLOCKED:
- none
