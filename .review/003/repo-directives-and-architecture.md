AUDIT_LENS:
- repo-directives-and-architecture

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (baseline commit 2997073d4be7dacc0099306385f81fa66800df4c; diff fingerprint af3213bf7be3f3bdc38ba3cd46ebf00f5f54dc4a)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\003\diff.patch (read in full, all 7964 lines)

DIRECTIVE_LEDGER:
- AGENTS.md "NEVER use the multiple-choice question interface" -> this is about process, so the tree cannot show it. Not applicable to the tree.
- AGENTS.md "ALWAYS read the whole page or file before proposing a change to it" -> also process, and the tree cannot show it. PLAN_win_finish.md "Approval" restates it. Not verifiable from the tree.
- AGENTS.md "NEVER edit a file without first showing the exact change ... and waiting for a yes" -> PLAN_win_finish.md:17-22 waives it for "every edit it lists" and "every correction made afterwards to bring the work in line with this plan". Three edited spots are not listed by name:
  (a) docs/mdbook/src/manual-testing/02-command-line/01-help-lists-the-commands.md, which gets two WARNING callouts
  (b) 00-before-you-start/00-before-you-start.md, whose machine-change warning now covers the DACL and ~/.ssh/config
  (c) the "How ssh finds the agent" row of PLAN.md's "How the platforms differ" table
  Each one is needed to keep the work in line with the plan or with a rule the plan binds. (a) is needed because the new commands change `--help`, and conventions.md says "Captured output is never replaced". (b) is needed because conventions.md requires that Before You Start "warns that the tests change the machine". (c) is needed because PLAN.md:18 says "Every change keeps the summary and the affected OS plans true", and PLAN.md:827 says "this table changes whenever one does". The plan's corrections clause covers all three. Status: honoured.
- AGENTS.md "When asked a question, answer only that question" -> not applicable to the tree.
- AGENTS.md "When reporting work, say exactly what was checked and how" -> PLAN_win.md:24-43 "Verified" names the unit tests and says "not run live" where nothing was run live. README_win.md is described as checked against the code's own strings, and I spot-checked those strings (EVIDENCE). Honoured where the tree can show it.
- CLAUDE.md -> none exists in the worktree (`ls CLAUDE.md` gives "No such file").
- Plan Objective (PLAN_win_finish.md:7-13): start waits for the pipe and notes `config`; setup, config, env and sudo-env exist; the manual tests cover them; the 05-start-warns test is runnable; README_win.md exists; PLAN.md and PLAN_win.md are updated -> all present in the diff. Honoured.
- Plan D1 (the forward-slash IdentityAgent path) -> windows_backend.rs `IDENTITY_AGENT_PATH = "//./pipe/openssh-ssh-agent"`, exported from platform lib.rs, and used by config_command.rs `managed_block()`. Honoured.
- Plan D2/D3 (the block only when needed; its place, markers, line endings and unterminated error) -> core ssh_config/managed_block.rs, cli config_command.rs `config_action`. Honoured. Adds BOM handling, which PLAN.md:922 records.
- Plan D4 (where ssh looks) -> WindowsBackend::ssh_finds_agent calls `ssh_endpoint(identity_agent(), SSH_AUTH_SOCK)` and `is_native_pipe`. Honoured.
- Plan D5 (the note after both start lines, and a detection failure gives no note) -> command.rs `start` and `ssh_note`, which matches `Ok(false)`. Honoured.
- Plan D6 (the pipe wait: 100 ms polls up to 5 s, otherwise ServiceStalled{Start}) -> windows_backend.rs `PIPE_POLL_INTERVAL`, `PIPE_WAIT_LIMIT`, `wait_for_pipe`. Honoured.
- Plan D7 (the env rules, the shell table, exact `--shell` matching, ordering) -> env_command.rs, env_shell.rs, env_output.rs. Honoured.
- Plan D8/D9 (`--account` SID canonicalised; the list printed once; no elevation when everything is in place) -> setup_command.rs `setup`, `setup_step`, `relaunch_arguments`; windows_setup.rs `canonical_account`. Honoured.
- Plan D10/D11, as aug-PLAN_win_finish.md corrects them (ACE `(A;;CCLCRPWP;;;<SID>)`; the combined allow rights need 0x25 or GA; aliases resolved through `full_sid`; the `dacl_allows_stop` signature with `full_sid`) -> windows_setup.rs `STOP_RIGHTS`, `STOP_ACE_RIGHTS`, `dacl_allows_stop`, `with_stop_ace`; LocalMemory wrapper; READ_CONTROL/WRITE_DAC access flags. Honoured as augmented.
- Aug, line 444 (atomic write through `config.sshepherd-new` then rename; a link is followed) -> config_command.rs `write`, `PENDING_SUFFIX`, `fs::canonicalize`. Honoured.
- Plan D12 (NotBuiltHere off Windows; `just check-cross` passes) -> command.rs arms under `#[cfg(not(windows))]`; `just check-cross` exits 0 (VALIDATION_RUN). Honoured.
- Plan D13 (not in scope: bridge mode, CI row, coverage.md) -> none of them is in the diff. Honoured.
- Plan Stage 1 (crate placement: SetupChange and SetupChangeKind in core/agent; ManagedBlock in core/ssh_config with a mod.rs of docs, mod and re-export only) -> honoured. Each type is in its own file, and both are re-exported from core lib.rs.
- Plan Stage 2 (Operation::FindSshAgent and Setup; platform error variants with `#[cfg(windows)]` `#[track_caller]` constructors; windows_setup.rs; local_memory.rs; workspace windows-sys feature `Win32_Security_Authorization`; Linux and macOS return NotImplemented) -> honoured. `not_implemented` lost its `#[cfg(not(windows))]` because Windows now uses it.
- Plan Stage 3.2 (Invocation in its own file; `run` returns ExitCode; `relaunch_elevated(extra)` on both elevation files; main skips the relaunch for setup) -> honoured. main.rs:64 calls `cli.command.relaunches_itself()` (command.rs `matches!(self, Self::Setup(_))`), not the plan's inline `matches!`. That is equivalent, and minor.
- Plan Stage 3.5 `config_action(existing, block, ssh_finds_agent)` -> the implementation adds a leading `path: &Path` (config_command.rs `config_action`) so that it can build `ConfigBlockUnterminated { path }`, which the plan's own mapping needs. Minor divergence, not in the aug.
- Plan Stage 4.2 "Then, elevated, it sets the start type to Manual, so the first two changes have something to do" (PLAN_win_finish.md:539) -> S59 runs `sshepherd disable --elevate`, which sets Disabled. Under D10, Manual would put "enable the SSH agent" already in place, so the plan's own goal and 15-setup/01's three `will change:` lines need Disabled. The tree is right and the plan line is wrong, but the aug does not record this. Minor (nothing breaks). An aug entry would close it.
- Plan Stage 2.6, test "rights of `LCSWRPLO` ... don't allow stop" -> replaced by `CCLCSWPLLO` (tests/windows_setup.rs `given_codes_that_spell_wp_across_a_boundary_...`). Under the aug's combined-rights rule, the original fixture could no longer exercise code splitting, and the new one does. Minor divergence, not in the aug.
- Plan Stage 4 / mdbook-manual-tests conventions -> numbering S59-S64 and T55-T57; SUMMARY order (15-18 after 14 and before common); the Next chain (14/06 -> 15, 18/01 -> Manual Testing); Used-by rows in common/setup and common/teardown; `__unverified__` on every new literal result; the 05-start-warns class added under the plan's explicit permission (PLAN_win_finish.md:521) -> honoured. `--elevate` commands sit outside `[!ELEVATED]` with the "Run this in your test console" NOTE, which matches the baseline pattern used by 03/02, 04/01, S02, S04 and others. The Git Bash `cd /d/git/sshepherd` example path matches baseline 14-other-agents/01.
- Plan Stage 5 (README_win.md; PLAN_win.md and PLAN.md updates; PLAN.md feature definitions unchanged apart from the env sentence) -> honoured. The only definition change is PLAN.md:728 "On Windows, `SSH_AUTH_SOCK` is needed only when it already names another agent."
- rust-standards "One type per file" -> every new type has its own file: ConfigAction, EnvArguments, EnvOutput, EnvShell, Invocation, SetupArguments, SetupStep, SetupChange, SetupChangeKind, ManagedBlock, LocalMemory, FakeBackend. Honoured.
- rust-standards "`mod.rs` holds only the module's docs, its `mod` declarations and its re-exports" -> commands/mod.rs, agent/mod.rs, ssh_config/mod.rs, backend/mod.rs and tests/mod.rs comply. Honoured.
- rust-standards "Default to `pub(crate)`" -> the only new `pub` items are core's API (SetupChange, SetupChangeKind, ManagedBlock and the trait methods) and the platform exports the CLI needs (`IDENTITY_AGENT_PATH`, `is_native_pipe`). Honoured.
- rust-standards imports ("One `use` statement per source crate"; no `super::`/`self::` paths) -> the separate `#[cfg(windows)] use crate::commands::{...}` in command.rs, and `#[cfg(windows)] use std::io;` in tests/error.rs, follow the baseline pattern for cfg-gated imports (baseline command.rs:7-8). No `super::` anywhere. Honoured.
- rust-standards "No `unwrap()`, `expect()` or `panic!` outside tests" / "No `as` casts" -> I ran the plan's two rg sweeps and both found nothing (VALIDATION_RUN). Honoured.
- rust-standards "Match your own enums exhaustively; no catch-all `_`" -> the `_` arms on SetupChangeKind (windows_backend.rs `make_setup_change`, setup_command.rs `setup_change_words` and `relaunch_arguments`) are forced by `#[non_exhaustive]` across crates, and the plan prescribes them (PLAN_win_finish.md:337, :420). Honoured.
- rust-standards "A `// SAFETY:` comment above every `unsafe` block and a `# Safety` section on every `unsafe fn`" -> every unsafe block in windows_setup.rs and local_memory.rs has a SAFETY comment. `LocalMemory::from_raw`, `sid_string` and `wide_string` each have `# Safety`. Honoured.
- rust-standards "named SCREAMING_SNAKE constant in the file of the type that owns it" -> new values are named constants. Some values now have a second name, listed under minor (EVIDENCE).

COVERAGE:
- Every file in the diff: Cargo.toml and Cargo.lock; PLAN.md; PLAN_win.md; README_win.md; aug-PLAN_win_finish.md; every changed and new file under crates/cli, crates/core and crates/platform (source and tests); every changed and new mdBook page (SUMMARY.md, 00-before-you-start, 02-command-line/01, 03-start-and-stop/05 and README, 14-other-agents/06, manual-testing README, 15-setup/*, 16-config/*, 17-env/*, 18-sudo-env/*, common/setup S59-S64 and README, common/teardown T55-T57 and README).
- Module boundaries and new dependency edges:
  - core <- platform <- cli is unchanged in direction.
  - New cli -> platform imports: `IDENTITY_AGENT_PATH`, `is_native_pipe`, `Operation`.
  - New cli-internal edges: commands::setup_command -> elevation (sanctioned by D9); elevation::command_line -> cli (`ATTACH_CONSOLE_FLAG`, moved from windows_elevation.rs); commands::env_command <-> commands::command (mutual, inside one module tree).
  - New platform-internal edges: windows_backend -> openssh::ssh_add (`AUTH_SOCK_VARIABLE`); windows_backend -> windows_setup; windows_setup -> windows_backend (`SERVICE_NAME`) and local_memory.
  - core's new ssh_config module does no file I/O, so it stays platform-neutral.
- Moves: `LONG_FLAG_PREFIX` and the argument building moved from windows_elevation.rs to command_line.rs `elevated_arguments`. I grepped every caller of `relaunch_elevated`, `elevated_arguments`, `start_agent` and `ssh_note`: main.rs:66, setup_command.rs:73, windows_elevation.rs:88, and the tests. All are updated, and compilation on Windows and the three cross targets confirms it.
- Deletions: no file was deleted. Within changed files, the "Not testable yet" cautions were removed from 03-start-and-stop/05, as the plan permits (4.1).
- Trait change: AgentBackend gains 3 methods. Every implementor in the tree implements them: WindowsBackend, LinuxBackend, MacosBackend and tests/fake_backend.rs FakeBackend. Cross-target `cargo check --all-targets` passing confirms the Linux and macOS ones.
- Not deeply assessed (other lenses' territory): runtime correctness of the DACL parse and edit, SID handling, the atomic-write semantics, and the adequacy of the unit tests.

REFERENCE_DOCS:
- AGENTS.md: read (in full).
- PLAN_win_finish.md (the plan): read in full.
- aug-PLAN_win_finish.md: read in full (it is in the diff).
- PLAN.md: read lines 1-340 (rules for every feature and the start/stop/enable/disable/autostart/--elevate/setup definitions), 674-843 (the config/env/sudo-env/bridge/CI/Platform README definitions and the platform tables) and 1029-1126 (decisions, tests and conventions), plus every diff hunk. Lines 340-673 (the key-command definitions, which the diff does not touch) were read only as headings.
- PLAN_win.md: read lines 1-90 and 460-519, plus every diff hunk (which covers the start/stop/setup/config/env/sudo-env/README sections). The untouched status/enable/keys/detection bodies between them were not read line by line.
- .claude/skills/rust-standards/SKILL.md: read in full.
- .claude/skills/mdbook-manual-tests/SKILL.md: read in full.
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read in full.

EVIDENCE:
- Duplicated values, all minor and all with the same value today:
  - crates/cli/src/commands/env_command.rs:25 `NATIVE_PIPE = r"\\.\pipe\openssh-ssh-agent"` repeats crates/platform/src/backend/windows_backend.rs:49 `PIPE_PATH`.
  - `AUTH_SOCK_VARIABLE = "SSH_AUTH_SOCK"` is defined at crates/cli/src/commands/env_command.rs:17 and crates/cli/src/commands/env_shell.rs:6, and also at crates/platform/src/openssh/ssh_add.rs:13.
  - `LONG_FLAG_PREFIX = "--"` is defined at crates/cli/src/commands/setup_command.rs:17 and crates/cli/src/elevation/command_line.rs:10.
  Found by text search (rg/grep for the literals), which is the right tool for literal constants.
- docs/mdbook/src/manual-testing/common/setup/S59-recorded-service-settings-and-disabled-agent.md, step 5, runs `sshepherd disable --elevate`. PLAN_win_finish.md:539 says "sets the start type to Manual". D10 (PLAN_win_finish.md:175) puts "enable" in place for any start type other than Disabled.
- crates/cli/src/main.rs:64 `if cli.elevate && !cli.command.relaunches_itself() && !is_elevated()?` against PLAN_win_finish.md:392.
- The From<PlatformError> impl (crates/cli/src/error/mod.rs:860-884) still builds `NeedsElevation` inline, which predates this diff. The new `needs_elevation` constructor (error/mod.rs:740-750) is the one `#[track_caller]` constructor for the variant.
- README_win.md strings checked against code by grep: INSTALL_HINT (windows_backend.rs:61), ENABLED_MESSAGE and ALREADY_ENABLED_MESSAGE (command.rs:142,145), PRIVATE_KEY_LABEL and PUBLIC_KEY_LABEL (keys_command.rs:73,76), SSH_USES_PREFIX, OTHER_AGENT_WARNING_PREFIX and NATIVE_NAME (command.rs:48,53,62), the locking error (cli error/mod.rs:121), and AUTOMATIC_LABEL (core startup_type.rs:10). All match.
- Baseline mdBook precedent for `--elevate` outside `[!ELEVATED]`: `git grep -B3 -- '--elevate$' HEAD -- docs/mdbook/src/manual-testing` shows the same NOTE plus a plain block in 03/02, 04/01, 05/01, 13/02, S02, S04 and others.
- The tree was unchanged throughout. `git status --porcelain` before the review matched the output at the end of it, compared with diff against a saved copy: "status unchanged".

VALIDATION_RUN:
- `cargo fmt --all --check` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings` -> exit 0
- `cargo test --workspace` -> exit 0 (no failures)
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` -> exit 0
- `just check-cross` (cargo check --workspace --all-targets for x86_64-unknown-linux-gnu, aarch64-unknown-linux-gnu and aarch64-apple-darwin) -> exit 0
- `mdbook build docs/mdbook` -> exit 0. No warnings or errors in the log. The book is not a runbook book (book.toml), so `runbook check` does not apply.
- `git diff --check` -> exit 0
- `git ls-files --others --exclude-standard | grep -v '^\.review/' | xargs -r rg -n '[ \t]+$'` -> nothing printed (rg found no trailing whitespace)
- `git diff -U0 -- crates | rg '^\+[^+]' | rg '<unwrap|expect|panic!|as-cast pattern from the plan>'` -> exit 1 (no match)
- `git ls-files --others --exclude-standard -- crates | xargs -r rg -n '<same pattern>'` -> nothing printed (no match)
- I did not run `just confidence` as a whole, because its `fmt` recipe runs `cargo fmt`, which rewrites source and is forbidden. I ran each of its other gates separately above. `cargo build` and `cargo build --release` were not run, but clippy, test and doc compile the same code.
- No result disagreed with what PLAN.md and PLAN_win.md claim (that `just confidence` and `just check-cross` pass). Test counts were not compared, by contract.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- none

MINOR_OPTIONAL_IGNORED:
- 13 minor items, in these categories:
  - values given a second name: 3 (NATIVE_PIPE vs PIPE_PATH; AUTH_SOCK_VARIABLE twice in the cli plus platform; LONG_FLAG_PREFIX twice in the cli)
  - plan divergences that are justified but not recorded in the aug: 4 (S59 disables rather than setting Manual; `config_action` gains `path`; `relaunches_itself()` instead of inline `matches!`; the `LCSWRPLO` fixture replaced by `CCLCSWPLLO`)
  - mdBook wording: 2 (15-setup/01 reads the start type with Get-Service rather than the plan's `sc.exe qc`; the 02-command-line/01 WARNING names the four new help lines without their exact text)
  - shape: 2 (command.rs and env_command.rs import each other; the `relaunch_arguments` find_map uses an `_ => None` catch-all)
  - error handling: 1 (`let _ = fs::remove_file(&pending)` in config_command.rs `write`, with a comment)
  - tests: 1 (the orchestration paths `env()`, `config()` with dry-run and printing, `setup()` printing and `sudo_env` have no unit test; the pure deciders behind them do; left to the verification lens)

NOT_VERIFIED:
- Process directives in AGENTS.md (whole-file reads before edits, never using the question dialog) cannot be checked from the tree.
- `cargo miri test` (rust-standards "Unsafe") was not run. The new unsafe code is Win32 FFI (windows_setup.rs, local_memory.rs), which Miri cannot execute.
- Live behaviour (UAC, service DACL writes, ~/.ssh/config writes) was not exercised, because the plan and the mdbook skill forbid running the manual tests.
- PLAN.md lines 340-673 and the PLAN_win.md bodies between lines 90 and 460 that the diff does not touch were not read line by line (see REFERENCE_DOCS).

ZERO_CHANGES_REQUIRED:
- yes
