AUDIT_LENS:
- code-api-error-and-data-flow

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (baseline commit 2997073d4be7dacc0099306385f81fa66800df4c; diff fingerprint 1528ad3999e0dfc2a4ade7a2a0bce0fab3aacd60)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\005\diff.patch (read in full, all 9143 lines)

DIRECTIVE_LEDGER:
- AGENTS.md "ALWAYS read the whole page or file before proposing a change": this is a process rule, so the diff can't show it. Not checkable from the tree.
- AGENTS.md "NEVER edit a file without first showing the exact change ... and waiting for a yes": PLAN_win_finish.md "Approval" grants this for every listed edit. Not checkable from the tree.
- AGENTS.md "When reporting work, say exactly what was checked and how": PLAN_win.md and PLAN.md now say "not run live" or "__unverified__" for every new feature. That is consistent with the tests being unit-only.
- Plan D1 (IdentityAgent with forward slashes): met. `IDENTITY_AGENT_PATH = "//./pipe/openssh-ssh-agent"` is in crates/platform/src/backend/windows_backend.rs, and crates/cli/src/commands/config_command.rs `managed_block()` uses it.
- Plan D2/D3 (managed block, top of file, line endings, BOM, unterminated marker): met. See crates/core/src/ssh_config/managed_block.rs `find`, `matches`, `apply_to` and `locate`, and the 12 tests in crates/core/src/tests/managed_block.rs.
- Plan D4 (ssh_finds_agent): met. `WindowsBackend::ssh_finds_agent` is `ssh_endpoint(identity_agent(), SSH_AUTH_SOCK)` then `is_native_pipe`.
- Plan D5 (note after either start line, no note on failure): met. crates/cli/src/commands/command.rs `start_report` and `ssh_note` use `matches!(..., Ok(false))`.
- Plan D6 (pipe wait, 100 ms / 5 s, ServiceStalled): met. `wait_for_pipe`, `PIPE_POLL_INTERVAL` and `PIPE_WAIT_LIMIT` are wired into `WindowsBackend::start` at windows_backend.rs:126-135.
- Plan D7 (env): met. See env_command.rs `env_report` and `env_output`, and env_shell.rs `parse`, `current` and `set_line`. The shell is parsed before `--start`.
- Plan D8/D9 (SID passed with --account, list printed once): met. See setup_command.rs `relaunch_arguments` and `change_lines`. `Cli::invocation` derives `relaunched` from `--attach-console`.
- Plan D10/D11 as corrected by aug-PLAN_win_finish.md (ACE `CCLCRPWP`, rights combined, aliases resolved through `full_sid`, 0x25 / GENERIC_ALL): met. See windows_setup.rs `STOP_RIGHTS`, `STOP_ACE_RIGHTS`, `dacl_allows_stop`, `rights_allowed` and `with_stop_ace`.
- Plan D12 (NotBuiltHere off Windows): met. The `#[cfg(not(windows))]` arms are in `Command::run` and `sudo_env_line`. The cross-checks compile them for all three targets.
- Plan 3.2 (`Command::run -> CliResult<ExitCode>`, `Invocation`, main skips the relaunch for setup, `relaunch_elevated(extra)`): met. Every caller was updated. Grep shows main.rs:65 and setup_command.rs:66 as the only callers of `relaunch_elevated`, and main.rs:67 plus tests as the only callers of `Command::run`.
- aug :444 (write beside the file, rename, follow a link, remove the pending file on failure, copy the DACL with `copy_file_access`): met. See config_command.rs `write`.
- rust-standards (no unwrap/expect/panic/as-casts in added lines, SAFETY comments, one type per file, given/when/then): the plan's own grep commands print nothing. I read the SAFETY comments in local_memory.rs, windows_setup.rs and windows_file_access.rs, and every `unsafe` block has one.

COVERAGE:
- Every file in the diff: Cargo.toml/lock, PLAN.md, PLAN_win.md, README_win.md, aug-PLAN_win_finish.md, every crates/* file (core, platform, cli, sources and tests), and every docs/mdbook page (setup, config, env, sudo-env tests; S59-S65; T55-T57; SUMMARY and README tables).
- Public API changes:
  - `AgentBackend` gains `ssh_finds_agent`, `setup_changes` and `make_setup_change`, all required. Grep finds four implementors (WindowsBackend, LinuxBackend, MacosBackend, cli tests FakeBackend), and all four implement the three methods.
  - New core exports: `SetupChange`, `SetupChangeKind` (both `#[non_exhaustive]`) and `ManagedBlock`.
  - New platform exports, Windows only: `IDENTITY_AGENT_PATH`, `is_native_pipe` and `copy_file_access`.
  - New error variants: `Operation::{FindSshAgent, Setup}`, `PlatformError::{AccountUnknown, AccountInvalid, SecurityRead, SecurityWrite}` and `CoreError::ManagedBlockUnterminated`. CLI `From<PlatformError>` and `From<CoreError>` cover them through the existing `_`/`Backend` and `Agent` arms. `AccessDenied { operation: Setup }` turns into `NeedsElevation`, which prints "setup needs administrator rights; ...".
- Error paths followed to what the user receives:
  - config: read failure gives ConfigRead; an unterminated block gives ConfigBlockUnterminated and nothing is written.
  - config write: failures in create, sync, DACL copy and rename give ConfigWrite. The pending file is removed and the original is left intact.
  - setup: a failed change gives SetupStopped after the `changed:` lines already printed. A process that isn't elevated and has no `--elevate` gets NeedsElevation(Setup).
  - env: an unknown shell is refused before `--start` touches the agent. A failed start leaves nothing on stdout.
  - start: an `ssh_finds_agent` error gives no note.
- Data flow traced:
  - The SID goes from `current_account` to the AllowStop `account`, then `--account`, then `canonical_account` in the elevated copy, then `with_stop_ace`.
  - The DACL is read as SDDL with DACL_SECURITY_INFORMATION only, has one ACE inserted at the end of the DACL range, and is written back with DACL_SECURITY_INFORMATION.
  - The `~/.ssh/config` text keeps its BOM and line endings through `apply_to`.
  - SSH_AUTH_SOCK and MSYSTEM are read once in `env` and passed to the pure `env_report` and `env_output`.

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN_win_finish.md (plan): read in full
- aug-PLAN_win_finish.md: read in full (in the diff and in the tree)
- PLAN.md: diffed sections read. Unchanged sections not re-read.
- PLAN_win.md: diffed sections read. Unchanged sections not re-read.
- .claude/skills/rust-standards/SKILL.md: read
- .claude/skills/mdbook-manual-tests/SKILL.md: read
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read

EVIDENCE:
- crates/platform/src/backend/windows_backend.rs:194-197: `ssh_finds_agent` never errors on Windows, as plan 2.4 says.
- windows_backend.rs `setup_changes` opens the service with QUERY_CONFIG|READ_CONTROL. `allow_stop` re-reads the DACL under READ_CONTROL|WRITE_DAC, and returns early when `dacl_allows_stop` is already true. So setup is idempotent.
- crates/platform/src/backend/windows_setup.rs:
  - `RIGHT_CODES` maps CC to SERVICE_QUERY_CONFIG (0x1), LC to SERVICE_QUERY_STATUS (0x4), WP to SERVICE_STOP (0x20) and GA to GENERIC_ALL. That matches the service access-right bits.
  - `STOP_RIGHTS` is 0x25, as aug :188 says.
- crates/cli/src/commands/setup_command.rs `setup_step`:
  - order is relaunched, then all in place, then dry-run, then `is_elevated`, then `--elevate` or NeedsElevation, matching plan 3.4 steps 1-6;
  - `is_elevated` is never consulted for the all-in-place and dry-run cases, and tests use the `must_not_ask` closure to show it.
- crates/cli/src/main.rs:64: `cli.elevate && !cli.command.relaunches_itself() && !is_elevated()?`. For setup's elevated copy, args are own `setup --elevate`, then `--account <SID>`, then `--attach-console <pid>` (tests/command_line.rs `given_setup_relaunch_...`). main does not relaunch it again. `setup` sees `relaunched` and makes the changes.
- crates/cli/src/commands/config_command.rs `write`:
  - `fs::canonicalize` gives a `\\?\` path, which goes to `copy_file_access`;
  - `given_file_with_its_own_access_list_when_written_then_keeps_it` exercises that path on a real tempdir and passes;
  - `given_file_that_cannot_be_replaced_when_written_then_config_write_and_file_as_it_was` covers the rollback.
- Live reads against this machine with the built debug binary. These are read-only; none of them writes:
  - `sshepherd setup --dry-run` read the real service DACL without admin, listed "already in place: enable", "already in place: start at boot" and "will change: let you stop ...", then "nothing changed, because of --dry-run". exit 0.
  - `SSH_AUTH_SOCK='\\.\pipe\sshepherd-test-nothing' sshepherd config --dry-run` showed the three-line block and "nothing written, because of --dry-run". exit 0.
  - `sshepherd config --dry-run` with nothing set printed "nothing to add: ssh already finds the SSH agent". exit 0.
  - `sshepherd env` run from Git Bash printed the nothing-to-set line and the Git Bash note on stderr. exit 0.
  - `sshepherd env --shell ksh` printed the unknown-shell message. exit 1.
  - `sshepherd sudo-env --install` printed the not-needed line. exit 0.
  - `sshepherd --help` lists setup, config, env and sudo-env between keys and help, as 02-command-line/01 now says.
- The README_win.md messages I spot-checked are in the code (grep): "enabled the SSH agent; `sshepherd start` starts it", "the SSH agent is already enabled", "private key, keep it secret:", "public key, give it to servers and sites such as GitHub:", "the SSH agent doesn't support locking", "warning: ssh uses", the INSTALL_HINT text, and "running (automatic) at".

VALIDATION_RUN:
- `git status --porcelain`, before, after the checks, and before writing this report: identical all three times (diffed).
- `cargo fmt --all --check`: exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings`: exit 0
- `cargo test --workspace`: exit 0, with every result line "ok" and none failed
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`: exit 0
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu`: exit 0
- `cargo check --workspace --all-targets --target aarch64-unknown-linux-gnu`: exit 0
- `cargo check --workspace --all-targets --target aarch64-apple-darwin`: exit 0
- `cargo check`: exit 0; `cargo build`: exit 0; `cargo build --release`: exit 0
- `mdbook build docs/mdbook -d <scratchpad>/book`: exit 0. It was built outside the tree so nothing under docs/ was written.
- `git diff --check`: exit 0
- Plan's trailing-whitespace and unwrap/expect/panic/as-cast greps over new and changed files: no matches.
- `just confidence` was not run as a single command, because its `fmt` recipe runs `cargo fmt` (it rewrites source), which the contract forbids. Every other recipe in it was run individually, as listed above.
- Where my results disagreed with the implementation's claims: nowhere. The claim that `just confidence` and `just check-cross` pass matches every component I ran.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- none

MINOR_OPTIONAL_IGNORED:
- 9 minor items, uncounted toward convergence:
  - (1) setup reads the DACL before relaunching. In a session without READ_CONTROL (outside the Interactive group), `setup --elevate` fails with "run it again with --elevate". That is niche, because UAC isn't usable there either.
  - (2) `SetupStopped` carries the inner error's Display. It shows two code locations, and inside an elevated copy it can advise `--elevate`.
  - (3) `config` reports "already up to date" while `ssh_finds_agent` is false, in edge cases (an earlier `IdentityAgent` line above the block, or `ssh -G` failing). The `start` note and `config` would then disagree.
  - (4) `env` prints "nothing to set: ssh finds the SSH agent ..." when only IdentityAgent points elsewhere. The plan's D7 mandates this.
  - (5) `dacl_allows_stop` ignores group ACEs, deny ACEs and composite codes such as KA/FA. The worst outcome is a redundant ACE, or "in place" despite a deny.
  - (6) A dangling-symlink `~/.ssh/config` is replaced by a regular file.
  - (7) The `AgentBackend::setup_changes` `# Errors` says "not one this operating system knows". `canonical_account` checks SID syntax only.
  - (8) Small divergences from the plan that the augmentation doesn't cover:
    - `config_action` takes an extra `path` argument;
    - the SDDL boundary test uses `CCLCSWPLLO` instead of `LCSWRPLO`;
    - S59 disables the agent rather than setting it to Manual. The plan's own stated goal needs Disabled.
  - (9) The off-Windows `NotBuiltHere` dispatch arms in `Command::run` and `sudo_env_line` have only the message test, with no dispatch test.

NOT_VERIFIED:
- No `semantic_graph` or `soul` index tools were available in this session. Caller and implementor questions were answered with Grep over crates/ instead: `impl AgentBackend for`, `relaunch_elevated(`, `.run(&`, `Operation::`. The crates are unpublished, so no out-of-tree implementor of `AgentBackend` could be checked.
- Live behaviour that changes the machine was not run, by design: `setup --elevate` (UAC, DACL write, start type), `config` without `--dry-run`, `start`'s pipe wait against a stopped agent, `env --start`. `allow_stop`/`set_service_dacl` and `wait_for_pipe` inside `WindowsBackend::start` have no unit test that reaches the real service. The manual-test pages, marked `__unverified__`, cover them.
- Tests for the `#[cfg(not(windows))]` code compile under check-cross but were not executed, because no Linux or macOS host was available.

ZERO_CHANGES_REQUIRED:
- yes
