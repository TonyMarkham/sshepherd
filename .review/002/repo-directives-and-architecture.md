AUDIT_LENS:
- repo-directives-and-architecture

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (commit 2997073d4be7dacc0099306385f81fa66800df4c; diff fingerprint 0f916590e83fe05325a8dc751bb964fcda9fd5d2)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\002\diff.patch (read in full, lines 1-7655; 39 tracked files changed plus every untracked file the diff carries, including aug-PLAN_win_finish.md)

DIRECTIVE_LEDGER:
- PLAN_win_finish.md "Approval" (lines 15-27) -> pre-approves every listed edit and later corrections, which is the "yes" AGENTS.md asks for in "NEVER edit a file without first showing the exact change ... and waiting for a yes". Every listed edit is present. Edits not named in the plan, each checked against the rule that requires it:
  - crates/cli/src/commands/setup_step.rs (`SetupStep`): rust-standards "One type per file".
  - crates/cli/src/tests/fake_backend.rs, plus the new tests in crates/cli/src/tests/command.rs and crates/platform/src/tests/windows_backend.rs: test support for listed behaviour.
  - docs/.../00-before-you-start/00-before-you-start.md: conventions.md:444-447 ("warns that the tests change the machine").
  - docs/.../02-command-line/01-help-lists-the-commands.md: a [!WARNING] added before the captured block, because conventions.md:338 says "Captured output is never replaced, and never given the class again". I ran `sshepherd.exe --help` and its output matches the warning: the four new lines come between `keys` and `help`, and the column width is unchanged.
  - PLAN.md's OS-summary row (PLAN.md:834) and its dependency table (PLAN.md:1008): PLAN.md:18 says "Every change keeps the summary and the affected OS plans true".
  - Status: satisfied. None of these was over-applied or left undone.
- AGENTS.md "ALWAYS read the whole page or file before proposing a change" -> can't be seen in the tree. See NOT_VERIFIED.
- AGENTS.md "NEVER use the multiple-choice question interface" and "answer only that question" -> do not apply to the diff.
- AGENTS.md "When reporting work, say exactly what was checked and how, and what was not checked" -> satisfied in the documents. PLAN_win.md's progress rows name the unit tests and say "not run live" where they weren't. The README row claims "Its commands and messages checked against the code's own". I spot-checked 11 strings from README_win.md with rg in crates/, and every one is in the code.
- Plan "Rules this plan holds to" (PLAN_win_finish.md:43-62), and PLAN.md "Conventions and development" (PLAN.md:1103-1113):
  - one type per file: satisfied. SetupChange, SetupChangeKind, ManagedBlock, LocalMemory, ConfigAction, EnvOutput, EnvShell, EnvArguments, SetupArguments, SetupStep, Invocation and FakeBackend each have their own file.
  - mod.rs holds only docs, `mod` and re-exports: satisfied in crates/cli/src/commands/mod.rs, crates/core/src/ssh_config/mod.rs and crates/platform/src/backend/mod.rs.
  - pub(crate) by default: satisfied. The new `pub` items are the core types, `IDENTITY_AGENT_PATH` and `is_native_pipe`, and the plan names all of them as API (sections 1.1, 1.3 and 2.4).
  - no unwrap, expect, panic or `as` casts: satisfied. Both of the plan's rg commands found nothing (see VALIDATION_RUN).
  - errors: satisfied. Each new variant has a #[track_caller] constructor: crates/cli/src/error/mod.rs:674-749, crates/platform/src/error/mod.rs:397-438, crates/core/src/error/mod.rs:267-273.
  - tests: satisfied. They live in src/tests/, every new name matches given_*_when_*_then_*, and each has given/when/then sections.
- Plan output rules (results on stdout, notes and errors on stderr):
  - `start`'s note uses eprintln (command.rs `start`).
  - `env` prints code on stdout and messages on stderr (env_output.rs `print`), and `env --start` sends its lines to stderr (env_command.rs).
  - `{file} gets this block:` starts with a path rather than lower case, but PLAN.md:695 sets that wording.
  - Status: satisfied.
- Decisions D1 to D13: all satisfied.
  - D1: windows_backend.rs `IDENTITY_AGENT_PATH`.
  - D2, D3: config_command.rs `config_action`, and managed_block.rs.
  - D4: `WindowsBackend::ssh_finds_agent` through `is_native_pipe`.
  - D5: command.rs `ssh_note`, after both result lines.
  - D6: `wait_for_pipe`, with `PIPE_POLL_INTERVAL` at 100 ms and `PIPE_WAIT_LIMIT` at 5 s.
  - D7: env_command.rs and env_shell.rs. Every message and line matches the plan's table.
  - D8: `relaunch_arguments`, plus `canonical_account` through ConvertStringSidToSidW.
  - D9: `setup_step` and the `!invocation.relaunched` list guard.
  - D10, D11: windows_setup.rs. It uses DACL_SECURITY_INFORMATION only, READ_CONTROL and WRITE_DAC, and LocalMemory for every LocalAlloc buffer.
  - D12: the `NotBuiltHere` arms in command.rs. check-cross passes for all three targets.
  - D13: coverage.md is untouched, and no CI was added.
- aug-PLAN_win_finish.md, all four entries: satisfied.
  - The ACE is `CCLCRPWP`: windows_setup.rs `STOP_ACE_RIGHTS`, and test docs 03 and S60.
  - The rights rationale is correct. windows_backend.rs `status` opens with QUERY_STATUS|QUERY_CONFIG and `stop` with STOP|QUERY_STATUS.
  - config writes to `.sshepherd-new`, calls `sync_all`, then `rename`. `fs::canonicalize` handles links, and the pending file is removed on failure (config_command.rs `write`).
- PLAN_win_finish.md 5.3 "The feature definitions don't change, except ... env" -> satisfied. The only change inside a definition is the sentence at PLAN.md:727-728.
- Stage 4 and the mdbook-manual-tests conventions -> satisfied:
  - SUMMARY.md order is right.
  - The Next chain: 14/06 goes to 15-setup/README.md, and 18/01 goes to ../README.md, where 14/06 led before.
  - The rows in common/setup/README.md and common/teardown/README.md link every new user, including S02, S52, S57, T01, T47 and T53.
  - New setup docs are numbered from S59, and teardown docs from T55.
  - 03/05 lost its cautions, gained `__unverified__` as plan 4.1 allows, and kept its Next card.
  - No added expected-result block lacks `__unverified__` (rg over the diff's added lines).
  - Running `--elevate` commands outside an [!ELEVATED] box, with the "Run this in your test console" note, follows the repository's existing precedent (git grep HEAD: S02, S04 and others).
- rust-standards "Match your own enums exhaustively; no catch-all `_`" -> satisfied. The `_` arms on `SetupChangeKind` in `setup_change_words` (setup_command.rs) and `WindowsBackend::make_setup_change` are required by `#[non_exhaustive]` across crates, and plan 2.4 and 3.4 ask for them.
- Module boundaries -> satisfied.
  - Edges still point core <- platform <- cli.
  - `ManagedBlock` is platform-neutral and does no I/O, so it sits correctly in core.
  - The new edges are cli -> `sshepherd_platform::{IDENTITY_AGENT_PATH, is_native_pipe}`, both cfg(windows), and the commands module -> elevation, for setup's own relaunch (D9). The plan sanctions both.
  - No files were deleted. `LONG_FLAG_PREFIX` and the argument building moved from windows_elevation.rs into command_line.rs `elevated_arguments`, and every caller compiles on all targets.
- Divergences from the plan that aug-PLAN_win_finish.md does not record. In each, the tree is right and the plan's statement is wrong. Classified minor, but worth adding to the augmentation so a later pass doesn't push the tree back:
  - (a) PLAN_win_finish.md:539 says the setup doc "sets the start type to Manual". S59 instead disables the agent (S59 step 5). Under D10, Manual would make `enable the SSH agent` already in place, which defeats the plan's own stated aim and the expected output of 15-setup tests 01 to 03.
  - (b) PLAN_win_finish.md:364's fixture `LCSWRPLO` has no `WP` across a code boundary at all. The tree's `LCSWPLLO` (crates/platform/src/tests/windows_setup.rs `given_codes_that_spell_wp_across_a_boundary_...`) does test that property.
  - (c) PLAN_win_finish.md:430: `config_action` takes `path` as an extra first argument.
  - (d) PLAN_win_finish.md:392: `!matches!(cli.command, Command::Setup(_))` became `Command::relaunches_itself`, which is equivalent.
  - (e) PLAN_win_finish.md:546 has the tester change the block by hand. The tree uses setup doc S63, which the skill requires: "never put setup or teardown steps on a test page".

COVERAGE:
- Every file in the diff:
  - Cargo.toml, PLAN.md, PLAN_win.md, README_win.md, aug-PLAN_win_finish.md.
  - crates/cli: commands/{command, mod, config_action, config_command, env_arguments, env_command, env_output, env_shell, invocation, setup_arguments, setup_command, setup_step}, elevation/{command_line, unsupported_elevation, windows_elevation}, error/mod, main, and tests/{command, command_line, error, mod, config_command, env_command, env_shell, fake_backend, setup_command}.
  - crates/core: agent/{agent_backend, mod, setup_change, setup_change_kind}, error/mod, lib, ssh_config/{mod, managed_block}, tests/{mod, managed_block}.
  - crates/platform: backend/{linux_backend, macos_backend, mod, windows_backend, windows_detection, local_memory, windows_setup}, error/mod, lib, operation, tests/{mod, windows_backend, windows_detection, windows_setup}.
  - Every changed or new mdBook page: SUMMARY, 00, 02/01, 03/05, 03 README, 14/06, the section README, the common setup and teardown READMEs, 15-setup/*, 16-config/*, 17-env/*, 18-sudo-env/*, S59-S64, T55-T57.
- APIs and operations: `AgentBackend` (3 new methods, every implementation including FakeBackend), `Command::run` and `relaunches_itself`, `relaunch_elevated(extra)`, `elevated_arguments`, `Invocation`, `Operation::{FindSshAgent, Setup}`, the platform and CLI error variants, and the lib.rs re-exports in core and platform.
- Precedent checked in HEAD with git grep: cfg-split `use` statements, `let _ =`, the Git Bash `cd /d/git/sshepherd` example (14/01), the "which the box leaves out" location note, and `--elevate` commands outside [!ELEVATED].

REFERENCE_DOCS:
- AGENTS.md: read (all 12 lines). There is no CLAUDE.md in the worktree.
- PLAN_win_finish.md: read in full.
- aug-PLAN_win_finish.md: read in full.
- PLAN.md: read in part. I read every diff hunk, lines 1-120 (including the rules for every feature), 300-360 (setup), 670-760 (config, env, sudo-env) and 1100-1125 (conventions).
- PLAN_win.md: read in part: every diff hunk, and lines 1-22.
- .claude/skills/rust-standards/SKILL.md: read in full.
- .claude/skills/mdbook-manual-tests/SKILL.md: read in full.
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read in full.

EVIDENCE:
- No caller or implementation is left out of date. Compiling every target proves it, and that is stronger than text search: `cargo clippy --workspace --all-targets` on Windows, and `cargo check --workspace --all-targets` for x86_64-unknown-linux-gnu, aarch64-unknown-linux-gnu and aarch64-apple-darwin, all exit 0. That covers every `AgentBackend` implementation (Windows, Linux, macOS, FakeBackend) and every caller of `Command::run(&backend, &invocation)` and `relaunch_elevated(&[])`.
- Help parity (D12): `target/release/sshepherd.exe --help` lists setup, config, env and sudo-env between keys and help. Exit 0.
- `sshepherd.exe env --shell ksh` printed `unknown shell ksh; give --shell bash, zsh, fish or powershell [crates\cli\src\commands\env_shell.rs:65:22]` and exited 1, as PLAN.md:733 and plan 3.1 require.
- README_win.md strings found in the code by `rg -F`:
  - INSTALL_HINT (windows_backend.rs)
  - "enabled the SSH agent; `sshepherd start` starts it", "the SSH agent is already enabled", "ssh uses:", "the Windows ssh-agent service" and "warning: ssh uses" (command.rs)
  - "private key, keep it secret:" and "public key, give it to servers and sites such as GitHub:" (keys_command.rs)
  - "doesn't support locking" (cli error/mod.rs)
  - "running (automatic) at" (core agent_status.rs and startup_type.rs)

VALIDATION_RUN:
- `git status --porcelain`, before and after, compared with `diff`: exit 0, identical.
- `cargo fmt --all --check`: exit 0.
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings`: exit 0.
- `cargo test --workspace`: exit 0, every result line ok, nothing failed.
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`: exit 0.
- `cargo check`: exit 0. `cargo build`: exit 0. `cargo build --release`: exit 0.
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu`: exit 0.
- `cargo check --workspace --all-targets --target aarch64-unknown-linux-gnu`: exit 0.
- `cargo check --workspace --all-targets --target aarch64-apple-darwin`: exit 0.
- `mdbook build docs/mdbook`: exit 0. It writes to docs/mdbook/book/, which .gitignore ignores.
- `git diff --check`: exit 0. It printed only LF-to-CRLF working-copy warnings for 5 files.
- `git ls-files --others --exclude-standard | grep -v '^\.review/' | xargs -r rg -c '[ \t]+$'`: no output, so no trailing whitespace in new files.
- The plan's unwrap/expect/panic/`as` rg over `git diff -U0 -- crates` added lines: no output (rg exit 1).
- The same rg over untracked crate files: no output (xargs exit 123, from rg's exit 1 for no match).
- `just confidence` was not run as a whole, because its `fmt` recipe runs `cargo fmt`, which rewrites files. I ran each of its other steps (check, clippy, test, doc, build, release) on its own, plus `cargo fmt --all --check`.
- No result disagreed with the implementation's claims: every gate the plan names passed for me. Per the contract, I did not compare test counts.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- none

MINOR_OPTIONAL_IGNORED:
- 16 minor, in these categories:
  - 5: plan divergences (a) to (e) above, missing from the augmentation.
  - 1: second names for existing values:
    - `AUTH_SOCK_VARIABLE` is declared again in cli env_command.rs and env_shell.rs, beside platform openssh/ssh_add.rs.
    - `NATIVE_PIPE` in env_command.rs repeats platform `PIPE_PATH`.
    - `LONG_FLAG_PREFIX` is declared in both cli setup_command.rs and elevation/command_line.rs.
  - 1: literal `;;`/`;;;` in `with_stop_ace`, beside `ACE_FIELD_SEPARATOR`, and `char::from(0_u8)` in `canonical_account`, beside `NUL`.
  - 1: `let _ = fs::remove_file(&pending)` in config_command.rs `write` is best-effort cleanup with a comment explaining why, which has precedent in main.rs.
  - 1: the documented test counts in PLAN.md and PLAN_win.md don't match the current tree. Not evaluated, per the contract.
  - 1: `SetupStopped`'s reason embeds the inner error's location, so the message carries two bracketed locations.
  - 1: PLAN_win.md:14 "How clients find it" doesn't mention IdentityAgent, though PLAN.md's summary row now does.
  - 1: managed_block.rs doc comments cite "decision D3 of PLAN_win_finish.md" rather than PLAN.md's new section.
  - 1: `sudo-env --install --elevate` on Windows would show a UAC prompt only to print that it isn't needed.
  - 1: the `SetupArguments.account` doc says only the relaunch passes it, though a user can pass it too.
  - 1: 17-env/05 assumes `SSH_AUTH_SOCK` is unset, but S02 doesn't unset it.
  - 1: 5 modified files have LF endings in the working copy. Git normalizes them on commit.

NOT_VERIFIED:
- The semantic_graph and soul MCP servers were not available in this session. Instead, compiling every target established that callers and implementations were updated (see EVIDENCE).
- `given_command_not_built_here_when_shown_then_says_so` (crates/cli/src/tests/error.rs, cfg(not(windows))) compiles under check-cross but was never run, because there is no Linux or macOS host.
- Live behaviour wasn't run: UAC relaunch with `--account`, the DACL write, start-type changes, the pipe wait's timing, and writes to `~/.ssh/config`. Plan D13 leaves these to the manual-testing pages.
- The AGENTS.md process rules can't be seen in the tree: reading whole files before changing them, and never using a multiple-choice dialog.
- `.claude/review/rules.md`, named at PLAN.md:1118, is absent from the worktree, so I didn't check against it.
- PLAN.md and PLAN_win.md were read in part, as listed under REFERENCE_DOCS, not line by line in full.

ZERO_CHANGES_REQUIRED:
- yes
