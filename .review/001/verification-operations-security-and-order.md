AUDIT_LENS:
- verification-operations-security-and-order

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (HEAD 2997073d; `git rev-parse HEAD^{tree}` matches)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\001\diff.patch (fingerprint a65e1b526b4f3a7acf0e1aff87b71b575887be67), read in full, lines 1-6762

DIRECTIVE_LEDGER:
- AGENTS.md "read the whole page or file before proposing a change": not applicable (review only; no change proposed or made).
- AGENTS.md "say exactly what was checked and how, and what was not checked" -> see VALIDATION_RUN and NOT_VERIFIED.
- PLAN_win_finish.md "Final verification" -> `just confidence` components, `just check-cross`, `mdbook build`, `git diff --check`, the trailing-whitespace check on new files, and both unwrap/expect/panic/`as` greps were all re-run by me. All exit 0, or print nothing where that is the pass. `cargo fmt` (the first step of `just confidence`) rewrites source, so I ran `cargo fmt --all -- --check` in its place.
- PLAN_win_finish.md 3.9 "command_line.rs (extended): the relaunch arguments with `--account` ..." -> the test that was added matches the plan's literal wording, but it does not exercise `relaunch_arguments` or `relaunch_elevated`'s ordering (MATERIAL 1).
- PLAN_win_finish.md 5.2/5.3 "Verified names the unit tests" -> PLAN_win.md:30, :239 and PLAN.md:1078 claim that the relaunch arguments with `--account` are unit tested. That overstates what the test covers (MATERIAL 1). PLAN.md:919 says `apply_to` keeps a byte order mark, and no test covers it (MATERIAL 3).
- PLAN_win_finish.md D6/D5 (pipe wait, note) -> built (windows_backend.rs:126, :250; command.rs:369-405); no unit test (MATERIAL 2).
- PLAN_win_finish.md D8/D9 (SID passed to elevated copy, list once, no elevation when all in place) -> built (setup_command.rs:48-110, main.rs:65); no test of the flow (MATERIAL 1, MATERIAL 2).
- PLAN_win_finish.md D12 (`NotBuiltHere` off Windows) -> compiles under check-cross. Its message test is `#[cfg(not(windows))]` and has never been executed (NOT_VERIFIED).
- PLAN.md rule "Nothing hard to undo without asking ... `config` changes only its own block in `~/.ssh/config`" -> a non-atomic rewrite can destroy the rest of the file (MATERIAL 4).
- rust-standards "Before saying Rust work is done" (fmt --check, clippy -D warnings, test, doc -D warnings) -> all pass, including in a clean target directory.
- mdbook-manual-tests "Run `mdbook build <book>`. It must exit 0" -> exit 0. This is not a runbook book (no runbook theme in book.toml), so `runbook check` does not apply. "Never run the tests" -> every new expected result carries `__unverified__`. The 03-05 block gaining the class is justified in plan 4.1 (it was never captured).

COVERAGE:
- Rust: every changed and new file in crates/core, crates/platform and crates/cli in the diff, including the `AgentBackend` trait change and all three backends, `windows_setup.rs` (SID, DACL read/write, SDDL parsing/editing), `local_memory.rs`, `wait_for_pipe`, `ssh_finds_agent`, `setup_changes`/`make_setup_change`, `setup_command.rs`, `config_command.rs`, `env_*`, `invocation.rs`, the `main.rs` elevation bypass, `relaunch_elevated(extra)`, and the new error variants in all three crates.
- Tests: every new or extended test file, checked against the behaviour it claims to pin. I confirmed from the `cargo test` log that each new test ran.
- Security boundaries: what the hidden `--account` and `--attach-console` flags can reach in the elevated copy; SDDL injection (blocked by the `canonical_account` round-trip); the scope of the new ACE (LCRPWP for one SID); READ_CONTROL listing without admin; `ssh -G` now spawned by `start`, `env --start` and `config`.
- Error disclosure: the new messages show local paths, the user-supplied `--account` text, and code locations to the local user only. Nothing reaches a remote party.
- Operator-facing: the persistent service-DACL change, the persistent `~/.ssh/config` block, the windows-sys feature addition (Cargo.lock unchanged), no new environment variables (only MSYSTEM and SSH_AUTH_SOCK are read), no migrations.
- Docs: README_win.md commands and messages checked against the constants in command.rs, keys_command.rs, error/mod.rs and windows_backend.rs. Also checked: PLAN.md, PLAN_win.md, SUMMARY.md, the 15-18 feature pages, S59-S64, T55-T57 (record/restore logic, the Next chain, the setup/teardown table rows), 03-05 and 00-before-you-start.
- Dependency order: one uncommitted change, so there are no intermediate commits to bisect. Trait methods and all three implementations land together, the Cargo feature lands with its first use, and `not_implemented` lost its `cfg(not(windows))` together with its new Windows caller.

REFERENCE_DOCS:
- .claude/references/review-contract.md: read
- PLAN_win_finish.md: read (no aug-PLAN_win_finish.md exists)
- AGENTS.md: read
- PLAN.md: read (feature definitions, rules, the changed sections)
- PLAN_win.md: read through the diff hunks, plus the tree lines cited
- .claude/skills/rust-standards/SKILL.md: read
- .claude/skills/mdbook-manual-tests/SKILL.md: read
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read

EVIDENCE:
- `relaunch_arguments`: crates/cli/src/commands/setup_command.rs:105 is private and has no test. The only test touching it, crates/cli/src/tests/command_line.rs `given_setup_relaunch_with_account_when_joined_then_arguments_come_back_unquoted`, passes a hard-coded `["setup","--elevate","--account","S-1-5-21-1-2-3-1001","--attach-console","4242"]` to `command_line()`. It never calls `relaunch_arguments` or `relaunch_elevated`.
- Setup flow: crates/cli/src/commands/setup_command.rs:58-89 and crates/cli/src/main.rs:65. No test calls `setup()`, and no CLI test has a fake `AgentBackend`. I searched crates/*/src/tests for `impl AgentBackend`: no match.
- Start: crates/cli/src/commands/command.rs:403 `ssh_note` (pub(crate), pure over the backend result) has no test. crates/platform/src/backend/windows_backend.rs:250 `wait_for_pipe` has no test.
- BOM: crates/core/src/ssh_config/managed_block.rs:68 `find` runs `locate(text)` on the raw text. :92-94 `apply_to` strips `BYTE_ORDER_MARK` first. :152-153 `is_marker` trims only `' '`. crates/cli/src/commands/config_command.rs:74 passes the raw `existing` (BOM included) to `config_action`, and :96 passes it to `apply_to`.
- Non-atomic write: crates/cli/src/commands/config_command.rs:131-132 `fs::write(path, contents)` truncates in place (CREATE_ALWAYS), then writes. No temp file, no rename, no backup.

VALIDATION_RUN:
- `git status --porcelain` before and after, diffed against a saved copy -> identical ("tree unchanged"). Every command below wrote only under the gitignored `target/` or under my scratchpad.
- `cargo fmt --all -- --check` -> exit 0
- `cargo check` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings` -> exit 0
- `cargo test --workspace` -> exit 0 (every new test listed in the diff ran and passed)
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` -> exit 0
- `cargo build` -> exit 0; `cargo build --release` -> exit 0
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu` / `aarch64-unknown-linux-gnu` / `aarch64-apple-darwin` -> exit 0 each (this is `just check-cross`)
- The first runs above were served from fingerprints already in `target/`. So I re-ran in a clean, separate target directory (`CARGO_TARGET_DIR=<scratchpad>/target`): clippy -D warnings -> exit 0, `cargo test --workspace` -> exit 0, doc -D warnings -> exit 0, check x86_64-unknown-linux-gnu -> exit 0, check aarch64-apple-darwin -> exit 0
- `mdbook build docs/mdbook -d <scratchpad>/book` -> exit 0
- `git diff --check` -> exit 0
- `git ls-files --others --exclude-standard | grep -v '^.review/' | xargs -r grep -nE '[ \t]+$'` -> no output
- The plan's two unwrap/expect/panic!/`as`-cast greps over changed and new files under crates -> no output
- Disagreement with the implementation's claims: no claimed command result failed to reproduce. The one disagreement is about coverage: PLAN_win.md:30, :239 and PLAN.md:1078 claim the relaunch arguments with `--account` are unit tested, and the test does not exercise them (MATERIAL 1).

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- MATERIAL 1: `setup`'s relaunch arguments are untested, and the docs say they are tested. crates/cli/src/commands/setup_command.rs:105 `relaunch_arguments` adds `--account <SID>` (D8). crates/cli/src/elevation/windows_elevation.rs `relaunch_elevated` must place it after the user's arguments and before `--attach-console`. Neither is exercised by any test. The test cited as covering them (crates/cli/src/tests/command_line.rs, `given_setup_relaunch_with_account_when_joined_then_arguments_come_back_unquoted`) quotes a literal array through `command_line()`. It would still pass if `relaunch_arguments` returned an empty Vec, used the wrong flag name, or picked the SID from the wrong change, or if `extra` were appended after `--attach-console`. Even so, PLAN_win.md:30 and :239 ("for the relaunch arguments with `--account`") and PLAN.md:1078 ("including `setup`'s relaunch with `--account`") record that it is verified.
  breaks: a regression here passes the full gate. When UAC elevates a standard user as a different administrator, the elevated copy then falls back to `current_account()` (the admin's SID). It grants the stop ACE to the admin, prints `changed: let you stop the SSH agent without administrator rights`, and exits 0. The user still cannot `stop` without `--elevate`, and anyone trusting the plan's "Verified" line believes the property is guarded.
- MATERIAL 2: no test drives the decision flow of the new commands. Nothing would fail if any of these regressed:
  - `setup` (setup_command.rs:58-89): every change in place exits 0 without elevating; `--dry-run` returns before the elevation branch even with `--elevate`; not elevated without `--elevate` gives `NeedsElevation{Setup}`; the relaunched copy skips the list; the first failure stops with `SetupStopped` after the `changed:` lines.
  - `main.rs:65`'s bypass, which lets `setup` relaunch itself.
  - `start`'s note (command.rs:403 `ssh_note`: note only on `Ok(false)`, none on `Err`, per D5).
  - `start`'s pipe wait (windows_backend.rs:126, :250, D6).

  `ssh_note` is a pure function over a backend result, in the same shape as the already-tested `next_step`. `setup` calls `is_elevated()` and `relaunch_elevated()` directly, so it cannot be unit tested as written. The only coverage is the manual pages 03-05 and 15-setup/01-05. Every expected result there is `__unverified__`, and PLAN.md/PLAN_win.md say these features were "not run live". So none of these paths has ever executed.
  breaks: for example, if the `arguments.dry_run` check moves below the `is_elevated()` branch, `sshepherd setup --dry-run --elevate` shows a UAC prompt and rewrites the service DACL machine-wide, contrary to PLAN.md's "`--dry-run` doesn't need it". If `ssh_note`'s polarity flips, every Windows user gets ``note: ssh won't find this agent yet; run `sshepherd config` `` on every `start`, even when `ssh` already finds the agent. The gate passes in both cases.
- MATERIAL 3: the byte-order-mark handling is untested, and `find` and `apply_to` disagree about it. PLAN.md:919 says `apply_to` "keeps ... a byte order mark at its start", and `apply_to` (managed_block.rs:92-94) strips the BOM before locating the block. `find` (:68) does not, and `is_marker` (:152-153) trims only spaces. So a start marker on the first line of a BOM file reads as `"\u{feff}# sshepherd: start of managed block"` and is not recognised. That is exactly where `config` writes the block in a BOM file. `config_command.rs:74` decides with `find` and `:96` writes with `apply_to`, so the two halves of one run see different files. No test in crates/core/src/tests/managed_block.rs or crates/cli/src/tests/config_command.rs uses a BOM.
  breaks: for a user whose `~/.ssh/config` starts with a UTF-8 BOM (older Notepad, or Windows PowerShell `Out-File -Encoding utf8`), after the first `sshepherd config`:
  - a second run never says ``the sshepherd block in {file} is already up to date``. It says `nothing to add: ssh already finds the SSH agent`, or, when `ssh` misses the agent, ``{file} gets this block:`` and ``added the sshepherd block to {file}`` for a block that is already there.
  - a block the user changed by hand is reported as "added", not "updated".

  PLAN.md's message contract for `config` gives wrong output, and the BOM path has no test that would catch it.
- MATERIAL 4: `config` rewrites `~/.ssh/config` in place, without atomicity. crates/cli/src/commands/config_command.rs:131-132 calls `fs::write`, which opens the existing file with truncation and then writes. There is no write to a temp file and rename, and no backup. PLAN.md rule: "Nothing hard to undo without asking. ... `config` changes only its own block in `~/.ssh/config`."
  breaks: if the write fails after the truncate (disk full, the process killed, power loss), the user's whole `~/.ssh/config` is left empty or partial: their `Host` entries, `User`, `ProxyJump` and keys. The only message is ``failed to write {file}: {reason}``, which does not say the file was lost, and nothing can restore it. A user who ran `config` only to add three lines loses their entire SSH configuration.

MINOR_OPTIONAL_IGNORED:
- 9 minor, not itemised. Categories:
  - the hidden `--account` accepts any SID, including well-known groups such as `WD`, and the list still says "let you" (an approved design choice in D8);
  - a hand-supplied `--attach-console` makes `setup` skip its list and ignore `--dry-run`;
  - `SetupStopped` carries two code locations, and an AccessDenied in the elevated copy advises `--elevate`;
  - `start`, `env --start` and `config` now spawn `ssh -G` (a hang risk from a `Match exec` that blocks), with no timeout;
  - no undo command or README_win.md guidance for reverting the DACL ACE or the config block;
  - `env --start`'s note points at `config` even though `env`'s own output fixes the variable;
  - adding required methods to a public trait is a breaking change (the crate is unpublished);
  - an unterminated block in a BOM file prints the "gets this block" lines before failing;
  - the `sudo_env` line has no unit test (PLAN_win.md says so honestly).

NOT_VERIFIED:
- `given_command_not_built_here_when_shown_then_says_so` (crates/cli/src/tests/error.rs, `#[cfg(not(windows))]`) and the `NotBuiltHere` arms were compiled by check-cross for Linux and macOS but never executed. There is no Linux or macOS runner on this machine.
- Every behaviour that changes the machine: UAC relaunch with `--account`, the service DACL read and write (`service_dacl`, `set_service_dacl`), `current_account`, `wait_for_pipe` against a real service start, `config` writing the real `~/.ssh/config` and the permissions a new file inherits, `env` in Git Bash. This follows the contract and plan D13, and the skill's "Never run the tests". None of the manual pages 15-18, the new S59-S64 or T55-T57 was run, and nor was 03-05.
- `cargo miri test` (rust-standards "Unsafe") for the new `unsafe` in windows_setup.rs and local_memory.rs: miri cannot run Win32 FFI. Not run.
- Whether Win32-OpenSSH accepts a UTF-8 BOM in `~/.ssh/config`. This bears on how often MATERIAL 3 occurs, not on whether it is wrong.

ZERO_CHANGES_REQUIRED:
- no
