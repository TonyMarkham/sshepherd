AUDIT_LENS:
- repo-directives-and-architecture

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (baseline commit 2997073d4be7dacc0099306385f81fa66800df4c; diff fingerprint a65e1b526b4f3a7acf0e1aff87b71b575887be67)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\001\diff.patch (read in full, lines 1-6762, every file section)

DIRECTIVE_LEDGER:
- Plan augmentation: no `aug-PLAN_win_finish.md` exists, so PLAN_win_finish.md is read as written.
- AGENTS.md "NEVER use the multiple-choice question interface": this is about the process, and the diff can't show it. Not applicable to the tree.
- AGENTS.md "ALWAYS read the whole page or file before proposing a change": also about the process. Not verifiable from the diff.
- AGENTS.md "NEVER edit a file without first showing the exact change ... and waiting for a yes": PLAN_win_finish.md "Approval" stands in for that yes for every edit the plan lists. I checked every edit the plan doesn't name explicitly, and each is covered:
  - PLAN.md "How the platforms differ" row: PLAN.md:827 says "this table changes whenever one does".
  - PLAN.md Dependencies row for `windows-sys`, and the new "sshepherd's block in `~/.ssh/config`" subsection: covered by the Objective "PLAN.md and PLAN_win.md say all of this" and by 5.3.
  - PLAN_win.md `stop` row and Progress, and the D12 paragraph: covered by plan line 41, "Stage 5 updates PLAN_win.md to match".
  - 00-before-you-start.md: required by conventions.md "Its `[!PURPOSE]` ... warns that the tests change the machine".
  - No edit falls outside the approval.
- AGENTS.md "When reporting work, say exactly what was checked and how, and what was not checked": partly breached, by two claims in the repository's own progress records. PLAN_win.md:30 and :239 claim unit tests for the relaunch arguments; see MATERIAL 2. README_win.md is recorded as "checked against the code's own", but it miscounts the passphrase prompts; see MATERIAL 3.
- AGENTS.md "When asked a question, answer only that question": not applicable.
- Plan "Rules this plan holds to", each checked against the diff:
  - one type per file: met. Each of `ConfigAction`, `EnvOutput`, `EnvShell`, `EnvArguments`, `SetupArguments`, `Invocation`, `SetupChange`, `SetupChangeKind`, `ManagedBlock` and `LocalMemory` has its own file.
  - `mod.rs` holds only docs, declarations and re-exports: met in `core/src/ssh_config/mod.rs`, `cli/src/commands/mod.rs` and `platform/src/backend/mod.rs`.
  - `pub(crate)` by default: met. `pub` is used only where the plan asks: the core types, `IDENTITY_AGENT_PATH` and `is_native_pipe`.
  - named constants: met, apart from duplicated names (minor, below).
  - no `as` casts, `unwrap`, `expect` or `panic`: met. I ran the plan's `rg` commands on changed and new files and both found nothing.
  - errors: met. Each new variant has a `#[track_caller]` constructor and a lower-case message without a full stop.
  - tests in `src/tests/`, named given/when/then: met.
- Decisions D1-D13 (plan), each checked against the code:
  - D1: met. `IDENTITY_AGENT_PATH` = `//./pipe/openssh-ssh-agent`.
  - D2: met. `config_action` returns NothingToAdd or Add depending on `ssh_finds_agent`.
  - D3: met. Marker texts, block at top, CRLF, byte order mark, unterminated-block error.
  - D4: met. `ssh_finds_agent` uses `ssh_endpoint` and `is_native_pipe`.
  - D5: met. `ssh_note` runs after both result lines, and an error gives no note.
  - D6: met. `wait_for_pipe` polls every 100 ms for up to 5 s, and failure gives `ServiceStalled`.
  - D7: met. `env_output`, the shell lines and escaping, and the order: shell, then `--start`, then output.
  - D8: met in code. Untested; see MATERIAL 2.
  - D9: met. `setup` skips the list when `relaunched`, and `main.rs` exempts `Setup` from the early relaunch.
  - D10: met. Three changes in order, with the plan's wording.
  - D11: met. `dacl_allows_stop`, `with_stop_ace`, `READ_CONTROL`/`WRITE_DAC`, and `LocalMemory`.
  - D12: met. `NotBuiltHere` arms, and the four cross-target checks pass without warnings.
  - D13: met. `coverage.md`, CI and bridge mode are untouched.
- Plan divergences that no augmentation covers. All are minor, because the tree meets the plan's stated intent and nothing breaks:
  - 3.5: `config_action` takes an extra leading `path: &Path`, at crates/cli/src/commands/config_command.rs:112-117.
  - 4.2: S59 disables the agent (S59:129 `sshepherd disable --elevate`) instead of setting Manual (plan line 539). The plan's own D10 makes "enable" already in place under Manual, so the plan's stated aim, "the first two changes have something to do", needs Disabled.
  - 2.6: the test fixture is `LCSWPLLO` instead of the plan's `LCSWRPLO`. The plan's string has no `WP` across a code boundary, so it couldn't test what the plan says it tests.
- Plan 4.1 / 4.2 / SUMMARY / Next chain: met. 03-start-and-stop/05 has its cautions removed, `__unverified__` added, and its Next card unchanged. SUMMARY puts 15-18 after 14 and before Common. The Next chain runs 14/06 -> 15 README -> ... -> 18/01 -> Manual Testing. The common setup and teardown tables are updated, setup docs number from S59, and teardown docs from T55.
- mdbook-manual-tests conventions:
  - Every new or changed literal expected result carries `__unverified__`: checked by grep, none missing.
  - Setup docs record state before changing it, and refuse to overwrite an earlier record (S59-S63).
  - Teardown docs restore it and end by confirming the baseline (T55-T57).
  - Breach: the captured page 02-command-line/01 no longer matches the code; see MATERIAL 1.
- rust-standards "Match your own enums exhaustively; no catch-all `_`": the `_` arms at windows_backend.rs `make_setup_change` and setup_command.rs `setup_change_words` are on `#[non_exhaustive]` `SetupChangeKind` from another crate. The compiler requires them, and the plan mandates them (2.4, 3.4). Not a finding.

COVERAGE:
- Every file section in the diff. The 35 modified tracked files: Cargo.toml, PLAN.md, PLAN_win.md, 8 cli files, 5 core files, 10 platform files and 9 mdBook files. The 64 new files: README_win.md, 9 cli command files, 4 cli test files, 2 core agent files, 2 ssh_config files, 1 core test file, local_memory.rs, windows_setup.rs and its test file, and 42 mdBook pages.
- Module boundaries and dependency direction:
  - core: the new `ssh_config` is pure text with no I/O, and `SetupChange` and `SetupChangeKind` are new trait types. Core gains no dependency.
  - platform: depends on core for the new types. `windows_setup.rs` and `local_memory.rs` are gated `#[cfg(windows)]` under `backend/`. `SERVICE_NAME` is widened only to `pub(crate)`.
  - cli: new edges to platform's `IDENTITY_AGENT_PATH`, `is_native_pipe` and `Operation`. All are used only from `#[cfg(windows)]` modules, and `lib.rs` exports both new items only `#[cfg(windows)]`.
  - No edge reversed, and no new crate dependency. The only Cargo change is the `windows-sys` feature `Win32_Security_Authorization`.
- Trait change: three methods are added to `AgentBackend`. All three implementers (Windows, Linux, macOS) are updated, and the compile on all four targets confirms nothing else implements it.
- `Command::run` and `relaunch_elevated` signature changes: every caller is updated, as the compile on all four targets confirms.
- No deletions or moves in the diff.
- Existing manual-test pages that depend on changed behaviour:
  - every page running `sshepherd start` was checked against those that point `ssh` elsewhere; only 03/05 overlaps, and the diff updated it;
  - T01 uses `Start-Service`, so it is unaffected by the new note;
  - 02-command-line/03 and /04 (clap errors) are unaffected;
  - 02-command-line/01 (`--help`) is affected and not updated: MATERIAL 1.
- README_win.md: each quoted message was checked by grep against the non-test code, and all were found. The prompt sequence was traced through `keys_command.rs:328` (`SshKeygen::generate`) and `ssh_add.rs:53` (`SshAdd::add`).

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md: read (Rules for every feature lines 43-85; definitions of start 117-148, setup 305-337, config, env, sudo-env and Platform READMEs 674-823; How the platforms differ 825-838; plus every edited hunk)
- PLAN_win.md: read in full where the diff edits it
- PLAN_win_finish.md (the plan): read in full
- .claude/skills/rust-standards/SKILL.md: read in full
- .claude/skills/mdbook-manual-tests/SKILL.md: read in full
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read in full

EVIDENCE:
- `sshepherd --help` from target/debug/sshepherd.exe now lists `setup`, `config`, `env` and `sudo-env` between `keys` and `help`. The captured blocks at docs/mdbook/src/manual-testing/02-command-line/01-help-lists-the-commands.md:21 and :52 (fenced `text expected-result`, no `__unverified__`) list only status..keys and help.
- README_win.md:67 says "It asks for a passphrase twice: once while making the key, and once while adding it."
  - `keys add-new` runs `ssh-keygen` on the terminal (crates/platform/src/openssh/ssh_keygen.rs:48-62), which asks "Enter passphrase" and then "Enter same passphrase again:" (captured at docs/mdbook/src/manual-testing/07-generate-keys/02-generate-a-key-with-a-passphrase.md:32).
  - Then `ssh-add` (crates/platform/src/openssh/ssh_add.rs:53-63) asks once more.
  - That is three prompts, not two.
- crates/cli/src/commands/setup_command.rs:105 `fn relaunch_arguments` is the only code that passes `--account <SID>` (D8), called at :78. No test calls it: `rg relaunch_arguments crates/cli/src/tests` finds nothing.
  - crates/cli/src/tests/command_line.rs:99 `given_setup_relaunch_with_account_when_joined_then_arguments_come_back_unquoted` quotes a hand-written array with `joined`, and never calls `relaunch_arguments`.
  - PLAN_win.md:30 says "Unit tests for ... the relaunch arguments", and PLAN_win.md:239 says "and for the relaunch arguments with `--account`".
- Constants the CLI duplicates (minor):
  - env_command.rs:17 and env_shell.rs:6 each define `AUTH_SOCK_VARIABLE`, which `platform/src/openssh/ssh_add.rs:13` already names.
  - env_command.rs:25 `NATIVE_PIPE` duplicates `windows_backend.rs:49` `PIPE_PATH`.
  - setup_command.rs:16 `LONG_FLAG_PREFIX` duplicates `windows_elevation.rs:36`.
- Text search was used for the literal checks: constants, messages and doc strings. Symbol questions (callers, trait implementers) were settled by compiling on four targets, because no semantic_graph tool is configured in this worktree (no `.mcp.json`).

VALIDATION_RUN:
- `git status --porcelain` before and after: identical (`diff` exit 0). The tree is unchanged by this review. Builds wrote only to gitignored `target/` and `docs/mdbook/book/`.
- `cargo fmt --all --check` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings` -> exit 0
- `cargo test --workspace` -> exit 0 (no failures)
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` -> exit 0
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu` -> exit 0, no warnings
- `cargo check --workspace --all-targets --target aarch64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-apple-darwin` -> exit 0, no warnings
- `mdbook build docs/mdbook` -> exit 0
- `git diff --check` -> exit 0 (only line-ending notices)
- `rg -n '[ \t]+$'` over the 52 untracked files outside `.review/` -> exit 1 (no matches)
- The plan's two forbidden-construct `rg` commands, on changed and on new crate files -> exit 1 each (no matches)
- `target/debug/sshepherd.exe --help` -> exit 0. The output disagrees with the captured page; see MATERIAL 1.
- No disagreement with a pass the implementation claimed: every gate the plan names passed here.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- 1. The captured `--help` test page is now wrong, and the diff neither updates it nor flags it. The rows for `setup`, `config`, `env` and `sudo-env` are missing from the expected-result blocks at docs/mdbook/src/manual-testing/02-command-line/01-help-lists-the-commands.md:21-38 and :52-69.
  - The diff adds four `Command` variants (crates/cli/src/commands/command.rs `Setup`, `Config`, `Env`, `SudoEnv`), and `sshepherd --help` now prints four more rows.
  - Those blocks were captured from a real run (no `__unverified__`), so conventions.md forbids silently rewriting them: "Captured output is never replaced, and never given the class again."
  - The diff touches neither the page nor PLAN_win.md's account of it.
  - breaks: the next tester who runs 02. Help Lists The Commands against this build sees steps 1 and 2 differ from their expected results. That is a false failure, reported as a regression when it isn't one.
  - rule: mdbook-manual-tests SKILL.md, "Add or change tests" step 2: "Every command, path, option and output on the page must come from the code". conventions.md: "Captured output is never replaced". Between them, the page must be raised with the user rather than left stale or quietly rewritten.
- 2. D8's SID hand-off has no test that would fail if it regressed, and PLAN_win.md records it as unit-tested.
  - `relaunch_arguments` (crates/cli/src/commands/setup_command.rs:105-119) picks the SID from the `AllowStop` change, and leaves out `--account` when the user gave one. Nothing calls it from a test.
  - The only related test (crates/cli/src/tests/command_line.rs:99) checks the quoting of a hand-written argument array.
  - breaks: if `relaunch_arguments` stops passing the SID, for example by returning empty, the elevated copy calls `setup_changes(None)` and grants stop to the elevated token's own account. Under over-the-shoulder UAC that is the administrator, not the user. The user's later `sshepherd stop` still needs admin.
  - No unit test catches it. The manual test 15-setup/03 can't either, because 00-before-you-start requires the tester to be in the Administrators group, where the elevated SID is the user's own.
  - PLAN_win.md:30 and :239 tell the next reader this path is unit-tested.
  - rule: AGENTS.md, "When reporting work, say exactly what was checked and how, and what was not checked." The contract also makes a changed behaviour with no test that would fail if it regressed material.
- 3. README_win.md:67 miscounts the passphrase prompts for `sshepherd keys add-new`.
  - It says "It asks for a passphrase twice: once while making the key, and once while adding it."
  - The code runs `ssh-keygen`, which asks for the passphrase and then "Enter same passphrase again:", then `ssh-add`, which asks again. That is three prompts.
  - PLAN_win.md records README_win.md as "checked against the code's own".
  - breaks: the README's stated reader, someone who has never used SSH (PLAN.md Platform READMEs), following section 4 on first setup, meets a confirmation prompt the guide said wouldn't come. They are left unsure whether something went wrong while creating their first key.
  - rule: PLAN_win_finish.md 5.1, "Every command and message in it must be the code's own". Review contract: "A comment that is wrong is material" (prose describing code).

MINOR_OPTIONAL_IGNORED:
- 8 minor, not itemised:
  - three plan-text divergences that meet the plan's intent (the `config_action` path parameter, S59 Disabled instead of Manual, the `LCSWPLLO` fixture);
  - duplicated constant names in the CLI (`AUTH_SOCK_VARIABLE` twice, `NATIVE_PIPE`, `LONG_FLAG_PREFIX`) where platform or elevation already names the value;
  - the `let _ = invocation;` placeholder in the non-Windows `Setup` arm;
  - PLAN.md's short root `README.md` for Platform READMEs, which this plan doesn't scope;
  - `config.sshepherd-test-backup` against the "`sshepherd-test-…`" naming note in Before You Start, which follows S56's precedent;
  - CLI orchestration (`setup` flow, `start` note, `sudo_env`, `wait_for_pipe`) with no unit test. The repository has no fake backend for commands, and this is the test lens's area.

NOT_VERIFIED:
- The AGENTS.md process rules (read whole files first, no multiple-choice dialog, show-then-wait outside the plan's approval) can't be seen in a diff.
- No semantic_graph or soul MCP tool is available in this session (no `.mcp.json` in the worktree). Caller and implementer completeness was settled by compiling on four targets instead of an index query.
- Live behaviour (UAC relaunch, DACL write, pipe wait, `~/.ssh/config` writes, Git Bash) can't be run here without changing the machine. The manual-testing pages are left to cover it, as the plan states.

ZERO_CHANGES_REQUIRED:
- no
