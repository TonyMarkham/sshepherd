AUDIT_LENS:
- repo-directives-and-architecture

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (baseline commit 2997073d4be7dacc0099306385f81fa66800df4c; diff fingerprint 1528ad3999e0dfc2a4ade7a2a0bce0fab3aacd60)

DIFF_REVIEWED:
- D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\005\diff.patch (read in full, lines 1-9143)

DIRECTIVE_LEDGER:
- AGENTS.md "NEVER use the multiple-choice question interface" -> nothing in the tree bears on it; not applicable to a diff.
- AGENTS.md "ALWAYS read the whole page or file before proposing a change to it." -> a process rule; the diff cannot show it. NOT_VERIFIED.
- AGENTS.md "NEVER edit a file without first showing the exact change, with the file and the lines it replaces, and waiting for a yes." -> PLAN_win_finish.md:17-22 makes the plan's approval that yes, but only for "every edit it lists" and "every correction made afterwards to bring the work in line with this plan". Code and mdBook edits are within the stages. Two groups of edits to PLAN.md and PLAN_win.md are not: see BLOCKING_FINDINGS 1.
- AGENTS.md "When asked a question, answer only that question" -> not applicable.
- AGENTS.md "When reporting work, say exactly what was checked and how" -> PLAN_win.md "Verified" cells name unit tests, and every new manual-test result is `__unverified__`. Spot-checked README_win.md's quoted messages against the code (rg on crates/: ENABLED_MESSAGE, ALREADY_ENABLED_MESSAGE, PRIVATE_KEY_LABEL, PUBLIC_KEY_LABEL, INSTALL_HINT, NATIVE_NAME, the locking error). All match. Consistent.
- CLAUDE.md -> not present in the worktree.
- PLAN_win_finish.md D1-D13 -> followed, with the corrections aug-PLAN_win_finish.md records (CCLCRPWP ACE, combined rights, alias SIDs, `full_sid` parameter, atomic write plus DACL copy, the extra CLI tests, the sixth 16-config test). The tree matches the augmentation on each point it covers. One divergence is not covered: S59 disables the agent where Stage 4.2 says Manual (MATERIAL_FINDINGS 1).
- PLAN_win_finish.md "Rules this plan holds to" -> these hold: one type per file (ConfigAction, EnvOutput, EnvShell, Invocation, SetupStep, SetupArguments, EnvArguments, LocalMemory, SetupChange, SetupChangeKind, ManagedBlock each have their own file); mod.rs files hold only docs, mods and re-exports; pub(crate) by default; constants have doc comments; messages are lower case with no full stop; errors use `#[track_caller]` constructors with locations; tests use given/when/then. Ran the plan's grep commands for unwrap/expect/panic!/as casts, on changed and on new files: no matches. Minor exceptions are counted below.
- PLAN_win_finish.md D12 / "just check-cross must still pass" -> passes (see VALIDATION_RUN).
- PLAN_win_finish.md D13 (coverage.md out of scope) -> coverage.md is not in the diff. Followed.
- PLAN_win_finish.md Stage 5.3 "The feature definitions don't change, except that the env definition gains a sentence" -> the only change inside the definitions is the env sentence (PLAN.md:727-728). Followed.
- rust-standards SKILL.md -> Cargo: tempfile is added as `{ workspace = true }` and already appears in the workspace and PLAN.md's licence table; windows-sys gains one feature at workspace level. Imports: ordering is followed; files gated by cfg have a second `use crate::` (counted as minor). Unsafe: every new `unsafe` block has a `// SAFETY:` comment and every `unsafe fn` has `# Safety`. `cargo miri test` was not run (see NOT_VERIFIED). Errors: one constructor per variant, and every new variant carries a location. Exhaustive matches: `_` arms appear only on the cross-crate `#[non_exhaustive]` SetupChangeKind, which the plan requires.
- mdbook-manual-tests SKILL.md + conventions.md -> layout and numbering (15-18 after 14), titles, SUMMARY order, Next chain (14/06 -> 15 README, 18/01 -> Manual Testing as before), Common tables and Used-by columns, setup docs that record state first and refuse to overwrite, teardown docs that restore and then confirm the baseline, every Claude-written literal marked `__unverified__`, `mdbook build` exit 0. The section is Windows-only (README.md "## Platforms: Windows."), so `All` in Platforms columns is correct. One conventions gap remains: MATERIAL_FINDINGS 2.
- Lens over-application check -> I did not apply the AGENTS.md yes-rule to code-level helper files (setup_step.rs, fake_backend.rs, local_memory.rs, the tempfile dev-dependency, the 00-before-you-start and 02-command-line updates). Each one carries out a listed stage or a convention the stage invokes.

COVERAGE:
- Every file in the diff: Cargo.toml/Cargo.lock, PLAN.md, PLAN_win.md, README_win.md, aug-PLAN_win_finish.md, all crates/cli, crates/core and crates/platform source and test files listed in the diffstat and the new-file sections, and every mdBook page, setup doc, teardown doc, README and SUMMARY change.
- Module boundaries and dependency direction:
  - core gains `ssh_config::ManagedBlock` and `SetupChange`/`SetupChangeKind`, with no new dependencies.
  - platform depends on core for the new types, and gains `windows_setup`, `windows_file_access` and `local_memory`, all cfg(windows).
  - cli depends on platform for `copy_file_access`, `is_native_pipe`, `IDENTITY_AGENT_PATH` and `Operation::Setup`, and on core for `ManagedBlock`.
  - No edge was reversed. Within platform, `windows_setup` imports `windows_backend::SERVICE_NAME` while `windows_backend` imports `windows_setup`, a sibling cycle (minor).
- Signature changes and their callers: `Command::run(&self, &B, &Invocation) -> CliResult<ExitCode>`, `relaunch_elevated(&[OsString])` in both elevation implementations, and the three new `AgentBackend` methods on Windows, Linux, macOS and the test FakeBackend. The compiler confirmed every caller on Windows and on the three cross targets.
- Moves: `LONG_FLAG_PREFIX` and the `--attach-console` argument building moved from windows_elevation.rs into `command_line::elevated_arguments`. `Error::not_implemented` lost `#[cfg(not(windows))]` and is now used on Windows. No files were deleted.
- Help output: ran the built `--help` and compared it with 02-command-line/01's captured block and its new WARNING.

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md: read (the sections the diff touches, plus the status definition and the platforms table in full context)
- PLAN_win.md: read (every hunk, with context)
- PLAN_win_finish.md: read in full
- aug-PLAN_win_finish.md: read in full (it is in the diff)
- .claude/skills/rust-standards/SKILL.md: read
- .claude/skills/mdbook-manual-tests/SKILL.md: read
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read
- .claude/references/review-contract.md: read

EVIDENCE:
- PLAN.md:833 (Admin needed for row), PLAN.md:846 (`status` -> "Partly built, run live"), PLAN_win.md:24 (`status` -> "Partly"), PLAN_win.md:70 and 72-73 (new "Gaps from the definition"), PLAN_win.md:86-88 (new Progress item 1), PLAN_win.md:93 (`start` On Windows: batch-logon failure), PLAN_win.md:517 (order-of-work step 4 reworded).
- PLAN_win_finish.md:539 says "Then, elevated, it sets the start type to Manual". docs/mdbook/src/manual-testing/common/setup/S59-recorded-service-settings-and-disabled-agent.md:108-149 runs `sshepherd disable --elevate` and expects `Running  Disabled`. `rg -n 'Manual|Disabled|disabled' aug-PLAN_win_finish.md` finds no entry for it.
- docs/mdbook/src/manual-testing/02-command-line/01-help-lists-the-commands.md:21-25 and 58-62 add WARNINGs; `target/debug/sshepherd.exe --help` printed four new lines (setup, config, env, sudo-env) of several sentences each. No page gives their text.

VALIDATION_RUN:
- `cargo fmt --all --check` -> exit 0
- `cargo check --workspace` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings` -> exit 0
- `cargo test --workspace` -> exit 0 (no failures in any binary)
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` -> exit 0
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-apple-darwin` -> exit 0
- `mdbook build docs/mdbook` -> exit 0
- `git diff --check` -> exit 0 (CRLF warnings only)
- the plan's trailing-whitespace and unwrap/expect/panic!/as-cast greps over changed and new files -> no matches
- `target/debug/sshepherd.exe --help` -> exit 0
- `git status --porcelain`, before and after -> identical
- I did not run `just confidence` as a whole, because its `fmt` recipe runs `cargo fmt`, which rewrites source. I ran each of its other steps, with `fmt --check` in place of `fmt`. This agrees with the implementation's claim that confidence and check-cross pass; no result disagreed.

BLOCKING_FINDINGS:
- 1. PLAN.md and PLAN_win.md carry edits about `status` and `start` admin rights that are outside the approved edit list and are not corrections toward the plan:
  - PLAN.md:833: the Windows "Admin needed for" cell gains "and `status`, `start` and `stop` in a session outside the Interactive and Service groups ... until `setup`".
  - PLAN.md:846 and PLAN_win.md:24: `status` is downgraded from "Built"/"Yes" to "Partly built"/"Partly".
  - PLAN_win.md:70, 72-73 and 86-88: a new "Gaps from the definition" entry and a new progress item for `status`.
  - PLAN_win.md:93: the `start` "On Windows" paragraph adds the batch-logon failure.
  - PLAN_win.md:517: the order-of-work wording changes to suit the downgrade.

  Stage 5.2 limits PLAN_win.md's progress-overview changes to `start`, `setup`, `config`, `env`, `sudo-env` and `README_win.md` becoming built, and limits the `start` section to "the pipe wait and the note". Stage 5.3 limits PLAN.md to "the same changes for the Windows column" plus the listed sections. D13 puts `status` work out of scope. This diff does not change `status`'s code, and aug-PLAN_win_finish.md does not mention any of these edits.

  breaks: the user's design record. PLAN.md now says, without their yes, that `status` no longer meets its definition ("#### Admin: Not required", PLAN.md:97-98) and that three commands need admin in non-interactive sessions. The user, and any later plan built from PLAN.md, inherits a downgraded feature and a new per-OS admin requirement they never approved. The fix touches no code: either get the user's explicit yes for these lines, or revert them and record the observation in the work report or aug file for the user to decide.

  The other unlisted PLAN.md edits follow directly from approved decisions and are not part of this finding: the "How `ssh` finds the agent" row (D2), the windows-sys Dependencies row (Stage 2.3's new feature), and the Crates/Holds cells (Stage 5.3 "Shared architecture names ...").

  rule: AGENTS.md: "NEVER edit a file without first showing the exact change, with the file and the lines it replaces, and waiting for a yes." PLAN_win_finish.md:17-22: "The user has approved this plan in full: every edit it lists ... That approval is the yes AGENTS.md asks for before each edit. Make every edit this plan lists without stopping to show it or to wait for a yes. The same holds for every correction made afterwards to bring the work in line with this plan."

MATERIAL_FINDINGS:
- 1. S59 (docs/mdbook/src/manual-testing/common/setup/S59-recorded-service-settings-and-disabled-agent.md:108-149) disables the agent. PLAN_win_finish.md:539 says the setup doc "sets the start type to Manual". The tree serves the plan's stated purpose ("so the first two changes have something to do"), which Manual could not achieve: under D10, `enable the SSH agent` is already in place for any start type except Disabled. The plan sentence is therefore wrong, and the tree is right. Stage 4.2 also describes one setup doc; the tree has two (S59, plus S60 for tests 04-05). That is needed because conventions forbid setup steps on test pages.

  breaks: the plan-vs-tree check. This is a divergence the augmentation does not cover, so a reviewer holding to PLAN_win_finish.md:539 would ask for the tree to go back to Manual. That would make tests 01-03's first expected line wrong (`already in place: enable the SSH agent`). The fix is an aug-PLAN_win_finish.md entry for line 539, not a tree change.

- 2. docs/mdbook/src/manual-testing/02-command-line/01-help-lists-the-commands.md:21-25 and 58-62 say only "Your output also has a line for each of those four commands ... between the `keys` line and the `help` line". They never give the text of the four new help lines. `--help` actually prints a multi-sentence description for each one (checked with `target/debug/sshepherd.exe --help`), and no unit test or other manual test checks that text.

  breaks: Stage 3.8 sets requirements on these help texts: `setup` names its changes and says `--dry-run` needs no admin, `env` gives the `eval` and `Invoke-Expression` lines, `sudo-env` says it isn't needed on Windows. A tester running 02/01 cannot check them, so a wrong or missing help text passes. Captured output must not be replaced, but a separate `text expected-result __unverified__` block holding the four lines, or an `[!EXPECTED]` that names them, would satisfy the rule.

  rule: conventions.md "Expected results": "An expected result is never vague. "It works" or "No errors" is not one; name the output, file, permission or state to look for."

MINOR_OPTIONAL_IGNORED:
- 14 minor, by category:
  - The same value defined in several places, 4: `NATIVE_PIPE` in cli env_command.rs repeats platform `PIPE_PATH`; `AUTH_SOCK_VARIABLE` is defined in cli env_command.rs, cli env_shell.rs and platform; `LONG_FLAG_PREFIX` is defined in both cli command_line.rs and setup_command.rs; `NUL`/`wide_nul` are defined in both platform windows_setup.rs and windows_file_access.rs.
  - Module cycle: windows_setup <-> windows_backend via SERVICE_NAME.
  - Small divergences from the plan's letter with no aug entry, 4: `config_action` takes `path`; `set_line(self)` where the plan has `&self`; `relaunches_itself()` where the plan has `matches!`; 15-setup/01 checks the start type with Get-Service where the plan names `sc.exe qc`.
  - Second `use crate::` or `use std::` statement forced by cfg gating (command.rs, tests).
  - A doc comment cites "decision D3 of PLAN_win_finish.md", a work plan (managed_block.rs).
  - A bare `char::from(0_u8)`, although the same file has `NUL` (windows_setup.rs `canonical_account`).
  - The `AccountInvalid` message starts with the SID, so it begins with an upper-case letter.
  - Test pages set `SSH_AUTH_SOCK` in step 1, and 17-env/06 asks the tester to substitute their repository path. Existing pages already do the same.
  - windows_setup.rs is about 590 lines, against "files stay small".

NOT_VERIFIED:
- AGENTS.md "read the whole file before proposing a change": a process rule the diff cannot show.
- `semantic_graph`/`soul` MCP tools are not available in this session. Caller completeness for the changed signatures was established by the compiler on Windows and on the three cross targets, not by an index query.
- `cargo miri test` (rust-standards "Unsafe") was not run. The new unsafe code is Win32 FFI, which Miri cannot execute, and the project's own gate (`just confidence`) does not include Miri.
- Live behaviour on the machine: UAC, the service DACL and start type, `~/.ssh/config` permissions, and Git Bash. These are left to the manual-test pages, as the plan says.

ZERO_CHANGES_REQUIRED:
- no
