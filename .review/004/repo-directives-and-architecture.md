AUDIT_LENS:
- repo-directives-and-architecture

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (baseline commit 2997073d4be7dacc0099306385f81fa66800df4c; diff fingerprint 83f23066cf9a80a9805417000666487a9500499e)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\004\diff.patch (read in full, all 8557 lines; 41 tracked files changed, 1425+/149-, plus every new file the patch lists)

DIRECTIVE_LEDGER:
- PLAN_win_finish.md "Approval" (plan approval stands in for AGENTS.md's per-edit yes) -> honoured. Every edit in the diff is one the plan or aug-PLAN_win_finish.md lists, or follows directly from one. Two edits sit outside the plan's literal Stage 5 list, and a rule in the repository requires one of them:
  - PLAN.md "How the platforms differ" rows ("Admin needed for", "How `ssh` finds the agent"). PLAN.md:827 requires them: "Each OS plan is the source for its column, and this table changes whenever one does."
  - PLAN_win.md `status` "On Windows" paragraph (Interactive/Service-group access). This is the reasoning behind the aug's CC correction. Checked against crates/platform/src/backend/windows_backend.rs:98 (status opens with QUERY_STATUS|QUERY_CONFIG) and crates/cli/src/error/mod.rs:874 (AccessDenied -> NeedsElevation); accurate.
- aug-PLAN_win_finish.md (overrides the plan) -> every entry is reflected in the tree:
  - ACE `(A;;CCLCRPWP;;;<SID>)`: windows_setup.rs `STOP_ACE_RIGHTS`
  - combined-rights `STOP_RIGHTS` check, `full_sid` parameter, alias handling: `dacl_allows_stop`, `rights_allowed`
  - hex test `0x25`/`0x10000000` vs `0x20`/`0x10`: tests/windows_setup.rs
  - LCRPWP-insufficient, split-ACE and alias tests: present
  - atomic write via `config.sshepherd-new` plus rename, and link-following via canonicalize: config_command.rs `write`
  - DACL copy via `copy_file_access` before the rename: present
- AGENTS.md "NEVER use the multiple-choice question interface" -> not applicable to a diff; nothing in the tree touches it.
- AGENTS.md "ALWAYS read the whole page or file before proposing a change" -> a process rule; it cannot be verified from the tree (NOT_VERIFIED).
- AGENTS.md "NEVER edit a file without first showing the exact change ... and waiting for a yes" -> covered by PLAN_win_finish.md "Approval" for the work. Not applied to this report: the review contract designates the report path. Applying it here would over-apply it.
- AGENTS.md "When reporting work, say exactly what was checked and how" -> this report follows it (VALIDATION_RUN and NOT_VERIFIED).
- Plan "Rules this plan holds to":
  - stdout/stderr split: start's note goes through eprintln; env messages go to stderr and code to stdout (EnvOutput::print); setup and config results go to stdout. Honoured.
  - one-line lowercase messages, no full stop: honoured.
  - `#[track_caller]` constructor per new error variant: honoured. CLI: ConfigRead, ConfigWrite, ConfigBlockUnterminated, UnknownShell, SetupStopped, NotBuiltHere, plus needs_elevation. Platform: AccountUnknown, AccountInvalid, SecurityRead, SecurityWrite. Core: ManagedBlockUnterminated.
  - one type per file: honoured. ConfigAction, EnvOutput, EnvShell, EnvArguments, SetupArguments, SetupStep, Invocation, SetupChange, SetupChangeKind, ManagedBlock, LocalMemory and FakeBackend each have their own file.
  - mod.rs only docs/mod/re-exports: honoured (commands/mod.rs, backend/mod.rs, ssh_config/mod.rs, agent/mod.rs).
  - pub(crate) default: honoured. `pub` only on IDENTITY_AGENT_PATH, is_native_pipe and copy_file_access (named by the plan or aug) and on the core API types.
  - no unwrap/expect/panic/`as` casts in added lines: honoured (grep of `+` lines found none, and no `#[allow`).
  - tests in src/tests with given/when/then: honoured.
- Plan D1-D13 -> the code matches each one:
  - D1: IDENTITY_AGENT_PATH
  - D2/D3: ManagedBlock and config_action
  - D4: ssh_finds_agent via ssh_endpoint and is_native_pipe
  - D5: start_report/ssh_note
  - D6: wait_for_pipe, PIPE_POLL_INTERVAL 100ms, PIPE_WAIT_LIMIT 5s
  - D7: env_output and EnvShell::set_line
  - D8: relaunch_arguments and canonical_account
  - D9: setup_step, relaunched suppresses the list, AllInPlace without elevating
  - D10: setup_changes_for order
  - D11: service_dacl, set_service_dacl, with_stop_ace, LocalMemory
  - D12: NotBuiltHere arms, which compile under check-cross
  - D13: coverage.md and CI untouched
- Plan 3.2 main.rs elevation gate -> implemented as `!cli.command.relaunches_itself()`. Equivalent to the plan's `!matches!(cli.command, Command::Setup(_))`, and tested in tests/command.rs.
- Plan 4.1 (03-05 page) -> both cautions removed, `__unverified__` added as the plan explicitly permits, Next card unchanged, and the README row fixed.
- Plan 4.2 Next chain:
  - 14-06 -> 15 README; 15-05 -> 16 README; 16-05 -> 17 README; 17-06 -> 18 README.
  - 18-01 -> `[Manual Testing](../README.md)`, which is where 14-06 led before. Honoured.
  - SUMMARY.md places 15-18 after 14 and before Common, and lists S59-S64 and T55-T57.
  - Used-by columns match every page's SETUP/TEARDOWN link (checked S02, S52, S57, S59-S64, T01, T47, T53, T55-T57).
- Plan 4.2 15-setup setup doc "sets the start type to Manual, so the first two changes have something to do" -> diverges. S59 disables the agent instead (`sshepherd disable --elevate`). The plan sentence contradicts itself: under Manual, "enable the SSH agent" is already in place (D10: "the start type isn't Disabled"). The tree follows the stated purpose. The aug doesn't record this divergence. No test page is wrong because of it: 15-01, 15-02 and 15-03 expect three `will change:` lines, which needs Disabled. Classed minor: no victim.
- mdbook-manual-tests conventions -> honoured where the repository's precedent applies:
  - S/T-numbered common docs: plan directs "numbered from S59 ... T55".
  - `--elevate` commands outside [!ELEVATED]: precedent in S02/S04/03-02.
  - Git Bash `cd /d/git/sshepherd` example path: precedent in 14-other-agents/01.
  - every Claude-written literal result carries `__unverified__`.
  - captured output in 02-command-line/01 is not replaced. A [!WARNING] before it describes the four new lines, and I checked that against the built binary's `--help` output (setup, config, env and sudo-env appear between keys and help).
- rust-standards "Cargo: Dependency versions ... declared once, in the workspace" -> honoured. platform `[dev-dependencies] tempfile = { workspace = true }`; the windows-sys feature was added at workspace level.

COVERAGE:
- Every file in the diff:
  - Cargo.toml/lock, PLAN.md, PLAN_win.md, README_win.md, aug-PLAN_win_finish.md
  - cli: command.rs, mod.rs, config_action/config_command/env_arguments/env_command/env_output/env_shell/invocation/setup_arguments/setup_command/setup_step, elevation command_line/unsupported/windows, error/mod.rs, main.rs, tests (command, command_line, config_command, env_command, env_shell, error, fake_backend, mod, setup_command)
  - core: agent_backend, agent/mod, setup_change, setup_change_kind, ssh_config/{mod,managed_block}, error, lib, tests (mod, managed_block)
  - platform: Cargo.toml, backend/{mod,linux,macos,windows_backend,windows_detection,windows_setup,windows_file_access,local_memory}, error, lib, operation, tests (mod, windows_backend, windows_detection, windows_setup)
  - every mdbook page added or changed (SUMMARY, section README, 00, 02-01, 03-05, 03 README, 14-06, 15-18 all pages, S59-S64, T55-T57, setup/teardown README tables)
- Module boundaries and dependency direction:
  - cli -> platform -> core is unchanged. No new edge is reversed.
  - core gains a pure-text `ssh_config::ManagedBlock` (OS-neutral, so it belongs in core).
  - platform gains Windows-only DACL code and exports IDENTITY_AGENT_PATH, is_native_pipe and copy_file_access, as the plan and aug name them.
  - cli consumes those.
- AgentBackend trait growth: the three methods are implemented by WindowsBackend, LinuxBackend, MacosBackend and the CLI's test FakeBackend. Completeness is proven by compiling all four targets.
- Moves: LONG_FLAG_PREFIX and the ATTACH_CONSOLE_FLAG import moved from windows_elevation.rs to command_line.rs. `relaunch_elevated` gained `extra`, and every caller (main.rs, setup_command.rs, unsupported_elevation.rs) was updated, which the compile proves. No files deleted.
- README_win.md: every quoted message is in the code. I grepped for each string in non-test crate sources (enable, already enabled, INSTALL_HINT, key-path lines, "doesn't support locking", "warning: ssh uses", "the Windows ssh-agent service", "ssh uses:", status line format).

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN.md: read (the diff hunks, plus the table header at PLAN.md:822-830)
- PLAN_win.md: read (the diff hunks)
- PLAN_win_finish.md: read in full
- aug-PLAN_win_finish.md: read in full
- .claude/skills/rust-standards/SKILL.md: read in full
- .claude/skills/mdbook-manual-tests/SKILL.md: read in full
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read in full
- .claude/references/review-contract.md: read in full

EVIDENCE:
- crates/cli/src/commands/command.rs:
  - `Command::relaunches_itself` (matches only Setup)
  - `run` returns `CliResult<ExitCode>`, with cfg-gated Setup/Config/Env arms and `sudo_env` twice under cfg
  - `start_report`, `ssh_note` (`matches!(backend.ssh_finds_agent(), Ok(false))`)
- crates/cli/src/main.rs `run`: `if cli.elevate && !cli.command.relaunches_itself() && !is_elevated()? { return relaunch_elevated(&[]); }`
- crates/cli/src/commands/setup_command.rs:
  - `setup_step` order: relaunched -> all in place -> dry_run -> is_elevated -> elevate/NeedsElevation
  - `relaunch_arguments` keeps a user-given `--account`
- crates/platform/src/backend/windows_backend.rs:
  - `setup_changes`, `setup_changes_for`, `make_setup_change` (catch-all `_ => NotImplemented(Setup)` for the non-exhaustive enum, as the plan directs)
  - `allow_stop`, `wait_for_pipe`
- crates/platform/src/backend/windows_setup.rs: `STOP_RIGHTS`, `STOP_ACE_RIGHTS = "CCLCRPWP"`, `dacl_allows_stop(sddl, account, full_sid)`
- crates/platform/src/lib.rs: Windows re-exports `IDENTITY_AGENT_PATH, INSTALL_HINT, is_native_pipe, copy_file_access`
- docs/mdbook/src/manual-testing/common/setup/S59-recorded-service-settings-and-disabled-agent.md step 5: `sshepherd disable --elevate` (this is the plan-divergence item above)
- `./target/debug/sshepherd.exe --help` (read-only, exit 0): the new subcommands are listed in the order setup, config, env, sudo-env between keys and help. This matches the [!WARNING] added to 02-command-line/01-help-lists-the-commands.md.

VALIDATION_RUN:
- `git status --porcelain` before, saved to the scratchpad -> baseline snapshot
- `cargo fmt --all --check` -> exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings` -> exit 0
- `cargo test --workspace` -> exit 0. Every test binary reported `ok`; no failures.
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` -> exit 0
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-unknown-linux-gnu` -> exit 0
- `cargo check --workspace --all-targets --target aarch64-apple-darwin` -> exit 0. Together these three are `just check-cross`. I ran them individually because `just confidence` runs `cargo fmt`, which would rewrite source.
- `mdbook build docs/mdbook` -> exit 0 (output goes to docs/mdbook/book, which is gitignored by .gitignore:12)
- `git diff --check` -> exit 0
- `git ls-files --others --exclude-standard | grep -v '^.review/' | xargs -r grep -nE '[[:space:]]+$'` -> no matches (grep exit 1, xargs 123)
- grep of the diff's added lines for `unwrap(`, `expect(`, `panic!(`, primitive `as` casts and `#[allow` -> no matches
- `./target/debug/sshepherd.exe --help` -> exit 0 (prints help only)
- `git status --porcelain` after -> identical to before (diff exit 0). I changed nothing apart from writing this report.
- Disagreements with the implementation's claims: none in results. I did not compare test counts (per the contract).

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- none

MINOR_OPTIONAL_IGNORED:
- 10 minor items:
  - (1) S59 disables the agent where the plan says "Manual". The plan contradicts itself and the aug doesn't record the change; nothing breaks.
  - (2) 15-01 checks the start type with Get-Service rather than the plan's parenthetical `sc.exe qc`.
  - (3) `config_action` takes an extra `path` parameter that isn't in the plan's signature.
  - (4) Second names for existing values:
    - `AUTH_SOCK_VARIABLE` in both cli env_command.rs and env_shell.rs (and platform ssh_add.rs)
    - `NATIVE_PIPE` in env_command.rs duplicates platform `PIPE_PATH`
    - `LONG_FLAG_PREFIX` in both setup_command.rs and elevation/command_line.rs
  - (5) The `wide_nul` and `NUL` helpers are duplicated in platform windows_setup.rs and windows_file_access.rs.
  - (6) windows_file_access.rs and local_memory.rs sit under `backend/` although neither is a backend.
  - (7) `let _ = fs::remove_file(&pending)` in config_command.rs `write` discards the cleanup error (a comment explains why).
  - (8) The PLAN_win.md `status` paragraph isn't in the plan's Stage 5 list. It is accurate.
  - (9) Small literals are embedded in format strings: `;;`/`;;;` in `with_stop_ace`, `'`/`export`/`set -gx` in `EnvShell::set_line`, and `char::from(0_u8)` in `canonical_account`.
  - (10) A code doc comment cites a task plan ("decision D3 of `PLAN_win_finish.md`" in managed_block.rs).

NOT_VERIFIED:
- semantic_graph and soul MCP tools were not available in this session. For "every implementor and caller updated" I relied on compiling the workspace and all targets on Windows, x86_64/aarch64 Linux and aarch64 macOS. That proves every trait impl and every `relaunch_elevated` call site, but it is not a symbol-index query.
- The AGENTS.md process rules ("read the whole file first", "show the change and wait for a yes") cannot be checked from the tree.
- I deliberately did not run any behaviour that changes the machine, as the plan says ("Never run a test page, a setup doc or a teardown doc"): the UAC relaunch, the DACL write, the service start-type changes, the pipe wait against the real service, and replacing a real `~/.ssh/config`. Every page's expected results remain `__unverified__`.
- clippy for non-Windows targets was not run. The repository's `check-cross` gate is `cargo check` only, and that passed.

ZERO_CHANGES_REQUIRED:
- yes
