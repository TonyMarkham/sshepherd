AUDIT_LENS:
- code-api-error-and-data-flow

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (baseline commit 2997073d4be7dacc0099306385f81fa66800df4c; diff fingerprint 83f23066cf9a80a9805417000666487a9500499e)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\004\diff.patch (read in full, all 8557 lines: 41 modified tracked files plus every new file it lists)

DIRECTIVE_LEDGER:
- AGENTS.md "read the whole page or file before proposing a change" / "never edit without showing the change": the plan's Approval section records the user's approval for every listed edit. I proposed no edits and wrote only this report.
- AGENTS.md "say exactly what was checked and how, and what was not checked": the VALIDATION_RUN and NOT_VERIFIED sections below do this.
- Plan D1 (IdentityAgent uses forward slashes): met. `IDENTITY_AGENT_PATH = "//./pipe/openssh-ssh-agent"` in windows_backend.rs. `managed_block()` in config_command.rs builds `IdentityAgent {IDENTITY_AGENT_PATH}`.
- Plan D2 and D4 (config writes only when ssh misses the agent; where ssh looks): met. `WindowsBackend::ssh_finds_agent` = `ssh_endpoint(identity_agent(), SSH_AUTH_SOCK)` plus `is_native_pipe`. `config_action` returns NothingToAdd or Add from that bool. It never errors on Windows.
- Plan D3 (block on top, line endings, BOM, unterminated block): met. `ManagedBlock::apply_to` and `locate` in crates/core/src/ssh_config/managed_block.rs. `config_action` maps `ManagedBlockUnterminated` to `ConfigBlockUnterminated` before any write.
- Plan D5 (note after either line; a lookup failure prints no note): met. `ssh_note` returns a note only on `matches!(.., Ok(false))`, and `start_report` attaches it to both lines.
- Plan D6 (pipe wait every 100 ms for up to 5 s, then ServiceStalled{Start}): met. `wait_for_pipe` with `PIPE_POLL_INTERVAL` and `PIPE_WAIT_LIMIT`. `start()` falls through to `service_stalled(Operation::Start, ..)`.
- Plan D7 (env): met. Git Bash detection, nothing-to-set wording, each shell's line and its escaping, shell parsed before `--start`, and nothing on stdout on error (`env_report`, `env_output`, `EnvShell::set_line`).
- Plan D8 and D9 (SID passed to the elevated copy; list printed once): met. `relaunch_arguments` appends `--account <SID>` before `--attach-console` (`elevated_arguments`). `setup` skips the list when `invocation.relaunched`. `canonical_account` round-trips the SID through `ConvertStringSidToSidW` and `ConvertSidToStringSidW`.
- Plan D10 and D11 as the augmentation corrects them (ACE `(A;;CCLCRPWP;;;SID)`, rights combined, `0x25` or GA, alias SIDs resolved through `full_sid`): met. `STOP_ACE_RIGHTS`, `STOP_RIGHTS`, `dacl_allows_stop`, `rights_allowed`, `rights_mask`, `with_stop_ace`.
- Augmentation on how `config` writes (pending file, sync, rename, DACL copied, ConfigWrite with the pending file removed): met in `config_command::write`, `write_whole` and `copy_file_access`.
- Plan D12 (NotBuiltHere off Windows): met. `just check-cross`'s three targets all compile (see VALIDATION_RUN).
- Plan "no unwrap/expect/panic/as casts": the plan's two rg commands found nothing.
- Plan Stage 4.2 for `15-setup` says "sets the start type to Manual". S59 disables the agent instead. The augmentation does not cover this divergence. It is directive territory, not mine, and the plan's own stated goal ("so the first two changes have something to do") needs Disabled, so I counted it as minor.

COVERAGE:
- Public API changes:
  - `AgentBackend` gains `ssh_finds_agent`, `setup_changes` and `make_setup_change`. Text search finds four implementors: WindowsBackend, LinuxBackend, MacosBackend and the test FakeBackend. Each one compiles on its target.
  - New public items: `SetupChange` and `SetupChangeKind` (both non_exhaustive), `ManagedBlock`, `CoreError::ManagedBlockUnterminated`, PlatformError `AccountUnknown`, `AccountInvalid`, `SecurityRead` and `SecurityWrite`, `Operation::FindSshAgent` and `Operation::Setup`, and the `IDENTITY_AGENT_PATH`, `is_native_pipe` and `copy_file_access` exports.
  - `PlatformError::not_implemented` lost its `cfg(not(windows))` because Windows now calls it.
  - The only places outside the platform crate that match on `SetupChangeKind` or `PlatformError` use `_` arms: `setup_change_words`, `make_setup_change` and `From<PlatformError>`.
- CLI signatures:
  - `Command::run` now returns `CliResult<ExitCode>` and takes `&Invocation`. Its only caller is main.rs:72.
  - `relaunch_elevated(extra)` has two callers: main.rs:66 passes `&[]`, and setup_command.rs:73.
  - `unsupported_elevation::relaunch_elevated` was updated to match.
- Error paths traced to what the caller receives:
  - config: ConfigRead, ConfigWrite, ConfigBlockUnterminated, KeyFolderCreate, HomeUnknown.
  - env: UnknownShell before any backend call, and start errors with nothing on stdout.
  - setup: AccessDenied → NeedsElevation{Setup} from `open_service`, `security_read_error` and `security_write_error`. ServiceMissing → AgentNotInstalled. SetupStopped wraps the first failing change. UAC decline and the relaunched exit code pass through main.
- Data flow:
  - The SID from the token goes through `relaunch_arguments`, then `--account`, `canonical_account`, `dacl_allows_stop` and `with_stop_ace`, then `set_service_dacl`.
  - `~/.ssh/config`: `read_to_string` (BOM kept), `find`/`matches`, `apply_to`, then `write` (canonicalized target, pending file, DACL copied, rename).
  - `SSH_AUTH_SOCK` and `MSYSTEM` are read once in `env`, then go through `env_report` and `env_output` to `EnvOutput::print`, with messages on stderr and code on stdout.
- Persistence and atomicity: the config write never truncates the user's file in place. Every failure after the pending file is created removes it. The read-only test proves the file is left as it was.
- Tests read: every new and extended test file in the diff, covering core managed_block, the platform's windows_setup, windows_backend and windows_detection, and the cli's config_command, env_command, env_shell, setup_command, command, command_line, error and fake_backend. Each changed behaviour above has a test that would fail if it regressed, except those counted under minor.
- Docs: every mdBook page, setup doc and teardown doc in the diff, plus README_win.md, PLAN.md, PLAN_win.md and aug-PLAN_win_finish.md.
  - I checked their quoted messages against the code's constants: enable, stop, disable, status, keys, setup, config, env and sudo-env.
  - I checked the order of the help lines against the `Command` variant order.

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN_win_finish.md (the plan): read
- aug-PLAN_win_finish.md (the augmentation): read
- PLAN.md: read where the diff changes it, and the hunks in the diff
- PLAN_win.md: read where the diff changes it, and the hunks in the diff
- .claude/skills/rust-standards/SKILL.md: read
- .claude/skills/mdbook-manual-tests/SKILL.md: read
- .claude/skills/mdbook-manual-tests/reference/conventions.md: not read in full. This lens does not judge whether the docs follow its conventions; the other lenses own that.

EVIDENCE:
- crates/platform/src/backend/windows_setup.rs:
  - `dacl_allows_stop` evaluates `granted & GENERIC_ALL != 0 || granted & STOP_RIGHTS == STOP_RIGHTS`. In Rust, `&` binds tighter than `==` and `!=`, and the hex tests (`0x25` and `0x10000000` true, `0x20` and `0x10` false) confirm the result.
  - `top_level_aces` and `top_level_parts` track paren depth, so a conditional ACE's nested parentheses never shift the SID. `splitn(7, ';')` keeps the SID in field 5.
- crates/platform/src/backend/windows_backend.rs `allow_stop`: re-checks `dacl_allows_stop` on a handle opened with READ_CONTROL|WRITE_DAC before writing, so running it again adds no duplicate ACE.
- `setup_changes_for` (windows_backend.rs): "start at boot" is in place only when the start type is AutoStart. `make_setup_change` order: enable, then `set_autostart(true)`, which refuses a Disabled service. The ordering prevents that refusal.
- crates/cli/src/commands/setup_command.rs `setup_step`:
  - relaunched → MakeChanges.
  - all in place → AllInPlace, and `is_elevated` is not called.
  - `--dry-run` → DryRun, and `is_elevated` is not called.
  - otherwise elevated → MakeChanges, `--elevate` → Relaunch, else NeedsElevation{Setup}.
  - main.rs skips its own relaunch for setup (`relaunches_itself`).
- crates/cli/src/commands/config_command.rs `write`:
  - `canonicalize` follows a link.
  - `PENDING_SUFFIX` makes the pending file sit beside the real target.
  - The steps run in order: `write_whole` (`sync_all`), then `copy_file_access` (only when the file existed), then `rename`.
  - On any error the pending file is removed with `let _` and a comment saying why, and `ConfigWrite` carries the user-facing path.
- crates/core/src/ssh_config/managed_block.rs `locate`: `split_inclusive('\n')` keeps each line's own ending. The `after` part starts with the end marker's ending, so the bytes outside the block are unchanged (the in-place test proves it).
- crates/cli/src/commands/env_command.rs `env_report`: `EnvShell::parse` runs before `start_report`. `started` lines are spliced at the front of `messages` only after success. The `FakeBackend::default()` test, whose `status` fails, proves the shell is checked first.
- The plan's added-line checks (unwrap, expect, panic, `as` casts, trailing whitespace) found nothing.

VALIDATION_RUN:
- `git status --porcelain` before and after: identical (I diffed them in the scratchpad). The tree is unchanged by this review apart from this report file.
- `cargo fmt --all -- --check` → exit 0
- `cargo check` → exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings` → exit 0
- `cargo test --workspace` → exit 0. Every test binary reported `ok`, with 0 failed.
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` → exit 0
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu` → exit 0
- `cargo check --workspace --all-targets --target aarch64-unknown-linux-gnu` → exit 0
- `cargo check --workspace --all-targets --target aarch64-apple-darwin` → exit 0
- `mdbook build docs/mdbook -d <scratchpad>/book` → exit 0. I sent the output to the scratchpad so nothing in the tree changed.
- `git diff --check` → exit 0. It printed only git's line-ending conversion warnings.
- `git ls-files --others --exclude-standard | grep -v '^.review/' | xargs -r rg -n '[ \t]+$'` → exit 123. That is xargs reporting rg's exit 1 ("no match"), and it printed nothing.
- `git diff -U0 -- crates | rg '^\+[^+]' | rg '<plan pattern>'` → exit 1, no match
- `git ls-files --others --exclude-standard -- crates | xargs -r rg -n '<plan pattern>'` → exit 123, no match, nothing printed
- I did not run `cargo fmt` (it rewrites files), `just confidence` (it runs `cargo fmt`), `cargo build` or `cargo build --release`. I ran their checking parts individually above.
- No result disagreed with what PLAN.md and PLAN_win.md claim: the gate passes, check-cross passes, and mdbook builds.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- none

MINOR_OPTIONAL_IGNORED:
- 11 minor, in these categories:
  - Test coverage (2):
    - The Windows `sudo-env` behaviour has no unit test. PLAN_win.md records this as deliberate.
    - The unprotected-DACL path of `copy_file_access` is untested. Only the protected case is tested, via icacls.
  - Imprecise or incomplete doc comments (2):
    - `AgentBackend::setup_changes` `# Errors` says "account is not one this operating system knows", but Windows checks only the SID's syntax, not that the account exists.
    - `config_in` `# Errors` omits KeyFolderCreate.
  - Edge-case UX or design (5):
    - `setup --elevate` in a session without READ_CONTROL fails before relaunching, with "run it again with --elevate". UAC cannot run there anyway.
    - An explicit `--shell powershell` still gets no code when `MSYSTEM` is set. This follows D7 as written.
    - `config`, `env` and `sudo-env` with `--elevate` relaunch elevated to no purpose.
    - A dangling `~/.ssh/config` link is replaced by a regular file.
    - A deny ACE for the user is not considered by `dacl_allows_stop`.
  - Cosmetic (1): `SetupStopped`'s reason embeds the inner error's location as well as its own. The same constants are also defined in several places: `AUTH_SOCK_VARIABLE` twice in the cli, `NATIVE_PIPE` versus `PIPE_PATH`, and `LONG_FLAG_PREFIX`.
  - Directive divergence (1): S59 disables the agent where plan 4.2 says "Manual". Other lenses own this.

NOT_VERIFIED:
- Windows API behaviour that only a live machine shows. The manual tests 15-setup and 16-config cover each of these, and their expected results are marked `__unverified__`:
  - `SetServiceObjectSecurity` with a descriptor holding only the DACL
  - `SetNamedSecurityInfoW` with `UNPROTECTED_DACL_SECURITY_INFORMATION` re-applying a DACL that contains inherited ACEs
  - the UAC relaunch carrying `--account`
  - `start`'s pipe wait against the real service
- No semantic index (semantic_graph or soul MCP) was available in this session. I answered "who calls / who implements" with text search (Grep and rg). Successful builds for Windows, Linux x86_64, Linux aarch64 and macOS aarch64 back those answers for every in-workspace caller and implementor. Implementors outside the workspace cannot be ruled out, but the crates are at version 0.1.0 and unpublished.
- .claude/skills/mdbook-manual-tests/reference/conventions.md was not read in full, so the docs were not checked against its conventions.

ZERO_CHANGES_REQUIRED:
- yes
