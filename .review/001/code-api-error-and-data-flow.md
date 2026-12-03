AUDIT_LENS:
- code-api-error-and-data-flow

BASELINE:
- 8be41bebb51c771483ad30fd81fac6021266cd4b (baseline commit 2997073d4be7dacc0099306385f81fa66800df4c; diff fingerprint a65e1b526b4f3a7acf0e1aff87b71b575887be67)

DIFF_REVIEWED:
- \\?\D:\temp\worktrees\2026-12-02-sshepherd-win-finish\.review\001\diff.patch (read in full, all 6762 lines)

DIRECTIVE_LEDGER:
- AGENTS.md "read the whole page or file before proposing a change": not applicable to a review (I propose no edits). I read the diff, the plan and every reference doc in full.
- AGENTS.md "say exactly what was checked and how, and what was not checked": met below under VALIDATION_RUN and NOT_VERIFIED.
- PLAN_win_finish.md augmentation: none (no `aug-PLAN_win_finish.md` in the worktree root).
- Plan D1 (forward-slash IdentityAgent): met. `IDENTITY_AGENT_PATH` = `//./pipe/openssh-ssh-agent` in crates/platform/src/backend/windows_backend.rs; `managed_block()` in config_command.rs builds `IdentityAgent {IDENTITY_AGENT_PATH}`.
- Plan D2 and D3 (config writes only when ssh misses the agent, block at the top, line endings, unterminated refusal): met for files without a byte order mark. The BOM path diverges; see MATERIAL 1.
- Plan D4 (`ssh_finds_agent` = ssh_endpoint + native-pipe compare, never errors on Windows): met. windows_backend.rs:192-195.
- Plan D5 (note after both start lines, no note on error): met. command.rs `start` and `ssh_note` (`matches!(.., Ok(false))`, line 403-408).
- Plan D6 (pipe wait, 100 ms / 5 s, NotFound-only retry, ServiceStalled{Start}): met. windows_backend.rs:126 and `wait_for_pipe`, `PIPE_POLL_INTERVAL`, `PIPE_WAIT_LIMIT`.
- Plan D7 (env decision table, Git Bash, quoting, unknown shell, order shell -> start -> print): met. env_command.rs `env`, `env_output`; env_shell.rs `set_line`. Checked live: `env --shell ksh` gives the unknown-shell error and exit 1.
- Plan D8 (SID passed with hidden --account, canonicalised by ConvertStringSidToSidW and written back): met. setup_command.rs `relaunch_arguments`; windows_setup.rs `canonical_account`; `allow_stop` re-canonicalises. No test covers `relaunch_arguments`; see MATERIAL 3.
- Plan D9 (list once, relaunched copy skips listing, all-in-place exits 0 without elevating): met. setup_command.rs:57-80; main.rs skips the pre-relaunch for `Command::Setup`.
- Plan D10 and D11 (three changes in order; DACL read with READ_CONTROL, DACL_SECURITY_INFORMATION only; code split, hex mask, deny ignored, insert before S:; LocalFree wrapper): met as written. The ACE-rights rationale the plan carries into the code comment does not hold; see MATERIAL 2.
- Plan D12 (NotBuiltHere off Windows; check-cross passes): met. All three cross targets checked with `--all-targets` exit 0, and cross clippy on x86_64-linux exits 0.
- Plan 3.2 (`Command::run` -> `CliResult<ExitCode>`, `Invocation`, `relaunch_elevated(extra)`): met. All callers updated, proved by `cargo check --all-targets` on Windows plus the three cross targets. Text search shows the only callers are main.rs:66, main.rs:72 and setup_command.rs:78.
- Plan 4.2 `15-setup` setup doc "sets the start type to Manual": diverges. S59 disables the agent instead. The plan statement is wrong: Manual would make "enable the SSH agent" already in place, contradicting test 01's expected list. Disabled matches the plan's stated goal ("so the first two changes have something to do"). I do not raise this as a finding.
- rust-standards "no unwrap/expect/panic, no as casts": no instances in the added crate code. I used the plan's rg checks by reading, and clippy -D warnings with the workspace lints passed.
- rust-standards "Match your own enums exhaustively; no catch-all `_`": `_` arms in `setup_change_words` and `make_setup_change` match a `#[non_exhaustive]` enum from another crate, so they are required there, not a violation.

COVERAGE:
- Every file in the diff header list and every new untracked file in the diff body. I read in full the Rust sources: core (agent_backend.rs, setup_change.rs, setup_change_kind.rs, ssh_config/managed_block.rs, ssh_config/mod.rs, error/mod.rs, lib.rs); platform (windows_backend.rs, windows_detection.rs, windows_setup.rs, local_memory.rs, linux_backend.rs, macos_backend.rs, error/mod.rs, operation.rs, lib.rs); cli (command.rs, mod.rs, config_action.rs, config_command.rs, env_arguments.rs, env_command.rs, env_output.rs, env_shell.rs, invocation.rs, setup_arguments.rs, setup_command.rs, error/mod.rs, main.rs, windows_elevation.rs, unsupported_elevation.rs); every new and extended test file.
- I traced these paths beyond the diff: `WindowsBackend::{status,start,stop,enable,set_autostart}`, `open_service`, `query_start_type`, `change_start_type`, `wait_while_pending`, `ssh_endpoint`, `endpoint_for`, `same_endpoint`, `identity_agent`, `KeyFileScan::default_directory`, `impl From<PlatformError> for cli::Error` (error/mod.rs:852-884), the CLI `stop`/`enable`/`disable` and `installed` helpers, and `Cli`'s global `--elevate` and `--attach-console`.
- Public API changes: `AgentBackend` gains 3 required methods (every implementor is LinuxBackend, MacosBackend and WindowsBackend, all updated; no test fakes exist). New pub items: `SetupChange`, `SetupChangeKind`, `ManagedBlock`, `IDENTITY_AGENT_PATH`, `is_native_pipe`, `Operation::{FindSshAgent, Setup}`, platform `Error::{AccountUnknown, AccountInvalid, SecurityRead, SecurityWrite}`, core `Error::ManagedBlockUnterminated`. The new platform error variants reach the CLI through the `_ => Backend` arm, except AccessDenied, which maps to NeedsElevation as the plan says.
- Error paths: I followed each to what the user sees. Setup access-denied gives "setup needs administrator rights; run it again with --elevate". Config read and write give ConfigRead/ConfigWrite. Unterminated gives ConfigBlockUnterminated. A failed setup change gives SetupStopped. Unknown shell gives UnknownShell. Off Windows, NotBuiltHere.
- Persistence: config reads, picks the action, prints, then creates `.ssh` and writes the whole file once with `fs::write`. Setup makes its changes in order, stops at the first failure, and a rerun is idempotent. The DACL write replaces the DACL only.
- Docs, within this lens: PLAN.md, PLAN_win.md and README_win.md claims about messages and behaviour, compared with the code; the mdBook pages' expected outputs, compared with the code's messages for setup, config, env and sudo-env.

REFERENCE_DOCS:
- AGENTS.md: read
- PLAN_win_finish.md (plan): read
- PLAN.md: read (diffed sections in full via the diff; the definitions it references via the plan)
- PLAN_win.md: read (diffed sections in full via the diff)
- .claude/skills/rust-standards/SKILL.md: read
- .claude/skills/mdbook-manual-tests/SKILL.md: read
- .claude/skills/mdbook-manual-tests/reference/conventions.md: read

EVIDENCE:
- BOM probe: a scratch crate outside the worktree (scratchpad/bomprobe) with a path dependency on crates/core, built and run with `cargo run -q`. For `"\u{feff}Host example\n    User me\n"`, `apply_to` writes the block after the BOM. `find` on that output then returns `Ok(false)` (no block found). For a stale block after a BOM, `find` returns `Ok(None)` and `apply_to` replaces the block. For an unterminated block after a BOM, `find` returns `Ok(..)` and `apply_to` returns Err.
- The live, read-only debug binary (`target/debug/sshepherd.exe`) shows the real FFI paths work without admin. `setup --dry-run` printed `already in place: enable the SSH agent` / `already in place: start the SSH agent at boot` / `will change: let you stop the SSH agent without administrator rights` / `nothing changed, because of --dry-run`, exit 0. Also: `config --dry-run` printed "nothing to add: ssh already finds the SSH agent", exit 0. `env` printed the Git Bash pair, exit 0. `env --shell ksh` gave the error with its location, exit 1. `sudo-env --install` printed its line, exit 0. `--help` and `setup --help` were checked too.
- The CLI `stop` opens the service via `backend.status()` first (command.rs `stop`, then `installed(backend.status()?)`). `WindowsBackend::status` opens `ServiceAccess::QUERY_STATUS | ServiceAccess::QUERY_CONFIG` (windows_backend.rs:98).
- `rg "relaunch_arguments|ssh_note|setup\(" crates/cli/src/tests/` gives no matches (text search). `rg "impl AgentBackend for" crates` finds only the three real backends, so no test double drives these flows.

VALIDATION_RUN:
- `git status --porcelain` before and after: identical (diffed the two captures; output "IDENTICAL"). The only file I wrote is this report; `.review/` was already untracked.
- `cargo fmt --all --check`: exit 0
- `cargo check`: exit 0
- `cargo clippy --workspace --all-targets --no-deps -- -D warnings`: exit 0
- `cargo test --workspace`: exit 0 (three library test binaries, all ok)
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`: exit 0
- `cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu`: exit 0
- `cargo check --workspace --all-targets --target aarch64-unknown-linux-gnu`: exit 0
- `cargo check --workspace --all-targets --target aarch64-apple-darwin`: exit 0
- `cargo clippy --workspace --all-targets --no-deps --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0
- `mdbook build docs/mdbook -d <scratchpad>/book`: exit 0 (built outside the tree)
- `git diff --check`: exit 0 (only CRLF conversion warnings). The trailing-whitespace scan of new untracked files printed nothing.
- I did not run `just confidence` as a recipe, because its `fmt` step runs `cargo fmt`, which rewrites source. I ran each of its other steps individually above, and `cargo fmt --all --check` in place of `fmt`. `just check-cross` is covered by the three cross checks.
- None of my results disagree with the implementation's claim, in PLAN.md and PLAN_win.md, that `just confidence` and `just check-cross` pass.

BLOCKING_FINDINGS:
- none

MATERIAL_FINDINGS:
- 1. `ManagedBlock::find` does not skip a UTF-8 byte order mark, but `apply_to` does. So on a BOM file, `config` never sees its own block, and it can pick the wrong action, print the wrong message, or let `--dry-run` pass a file the real run refuses.
  Where: crates/core/src/ssh_config/managed_block.rs:68-69. `find` calls `locate(text)` on the raw text. `apply_to` at :92-98 strips `BYTE_ORDER_MARK` first, then calls `locate(body)`. `is_marker` (:152) trims only spaces, so a first line of `\u{feff}# sshepherd: start of managed block` is not a marker for `find`. crates/cli/src/commands/config_command.rs:118 (`config_action`) chooses the action from `find` alone.
  Proved by the scratch probe above: `find` on what `apply_to` itself wrote returns `Ok(None)`.
  Consequences, all from config_command.rs:
  - When ssh finds the agent, a current block in a BOM file is reported as "nothing to add: ssh already finds the SSH agent" instead of "is already up to date".
  - A stale block is either left unchanged (NothingToAdd) or rewritten under the message "added the sshepherd block to …" instead of "updated …".
  - An unterminated block is not detected by `config_action`. `config --dry-run` prints the block and "nothing written, because of --dry-run", exit 0. The same command without `--dry-run` prints the block and then fails with ConfigBlockUnterminated at :96.
  PLAN.md:919 and PLAN_win.md:412 document BOM handling as built. No test has a BOM in it (crates/core/src/tests/managed_block.rs, crates/cli/src/tests/config_command.rs).
  breaks: users whose `%USERPROFILE%\.ssh\config` starts with a UTF-8 BOM (Windows PowerShell 5.1 `Set-Content -Encoding UTF8`, older Notepad). Every `sshepherd config` run on such a file can pick the wrong action or message, and `--dry-run` reports success for a file the real run refuses. The documented BOM behaviour also has no test that would fail if it regressed.
- 2. The comment on `STOP_ACE_RIGHTS` gives a reason that does not hold. PLAN_win.md repeats it.
  Where: crates/platform/src/backend/windows_setup.rs:114-118 says "`LC` and `RP` are there so that stopping works even outside the Interactive group, because `stop` opens the service with stop and query-status rights". PLAN_win.md:211 says "`LC` and `RP` are in it so that stop works for the user even outside the Interactive group".
  `sshepherd stop` reaches `backend.stop()` only after `installed(backend.status()?)` (crates/cli/src/commands/command.rs, fn `stop`). `WindowsBackend::status` opens `QUERY_STATUS | QUERY_CONFIG` (windows_backend.rs:98). QUERY_CONFIG is SDDL `CC`, which the added ACE `(A;;LCRPWP;;;<SID>)` does not grant. In the default DACL (the test fixture `DEFAULT_DACL`), only IU, SU, SY and BA have `CC`; AU has `RP` only.
  This mirrors plan D11's wording, so the user must choose the fix: add `CC` to `STOP_ACE_RIGHTS`, or correct the comment and PLAN_win.md.
  breaks: anyone who trusts the comment or PLAN_win.md, and in practice a user outside the Interactive group after `setup`, such as a Windows OpenSSH-server session or a batch or scheduled-task logon. For them, `sshepherd stop` fails with "status needs administrator rights; run it again with --elevate", although `setup` said "let you stop the SSH agent without administrator rights".
- 3. The data-flow-critical CLI orchestration added by this change has no test that would fail if it regressed.
  Where:
  - `relaunch_arguments` (crates/cli/src/commands/setup_command.rs:105) builds the `--account <SID>` that carries the user's SID to the elevated copy (D8).
  - The `setup` decision flow (setup_command.rs:57-89): relaunched copy skips the list; all-in-place exits 0 without elevating; `--dry-run` before elevation; NeedsElevation without `--elevate`; stop at the first failed change.
  - `ssh_note` (command.rs:403-408): note only on `Ok(false)`, none on error.
  The only related test is `given_setup_relaunch_with_account_when_joined_then_arguments_come_back_unquoted` (crates/cli/src/tests/command_line.rs:99). It passes a hand-written argument list through `joined()` and never calls `relaunch_arguments`. PLAN_win.md:30 and :239 list "the relaunch arguments (with `--account`)" as unit-tested. There are no `AgentBackend` test doubles, so none of these flows is driven.
  breaks: if `relaunch_arguments` regressed, for example by returning an empty Vec, every unit test would still pass. Under over-the-shoulder UAC, the elevated copy would then call `current_account()` and grant the stop ACE to the administrator account that approved the prompt, not to the user who ran `setup`. The user would be left unable to stop the agent while setup reports "changed:". The same holds for a regressed `ssh_note` (note on error, or missing on `Ok(false)`) and for the setup flow's order (for example, elevating on `--dry-run`).
- 4. The doc comment on `UP_TO_DATE_PREFIX` contradicts itself and the code.
  Where: crates/cli/src/commands/config_command.rs:24-26 says the constant is "What `config` says when the file's block is already as it should be, after the file's path. The path comes first in the message, after [`UP_TO_DATE_PREFIX`]". The constant is printed before the path (:77, `"{UP_TO_DATE_PREFIX} {} {UP_TO_DATE_SUFFIX}"`), and the path does not come first.
  breaks: a maintainer editing config's messages from the comment. It describes the opposite placement from the code, the same mistake the next comment (`UP_TO_DATE_SUFFIX`) describes correctly.

MINOR_OPTIONAL_IGNORED:
- 7 minor:
  - `SetupStopped` carries two code locations, the inner CliError's Display plus its own.
  - `GX` and GENERIC_EXECUTE (which includes SERVICE_STOP for services) are not recognised as allowing stop. Setup then adds a redundant ACE.
  - A user SID that SDDL writes as an alias (the built-in Administrator `LA`, or `--account BA`) never matches `dacl_allows_stop`. Every setup run then re-adds the ACE.
  - `fs::write` of `~/.ssh/config` is not atomic.
  - `setup` reads the service before deciding to relaunch, so a user who cannot read it gets "run it again with --elevate" even with `--elevate`.
  - `config` reports a current block "up to date" whatever its position relative to an earlier `IdentityAgent`. This follows plan D3.
  - The plan's S59 "Manual" wording versus the doc's Disabled (the plan is wrong; see the ledger).

NOT_VERIFIED:
- The `semantic_graph` and `soul` MCP tools were not available in this session. "Every caller updated" rests on `cargo check --all-targets` passing on Windows, x86_64-linux, aarch64-linux and aarch64-darwin, which is stronger than text search for this question, plus text search for the listing above.
- I did not run anything that changes machine state: `start`'s `wait_for_pipe` against a starting service, `make_setup_change` and `set_service_dacl` (the DACL write), the UAC relaunch and `--account` hand-off, `config` writing `~/.ssh/config`, and `env --start`. These are left to the mdBook pages, as the plan says. I ran only read-only commands (listed under EVIDENCE).
- Whether Win32-OpenSSH itself accepts a `~/.ssh/config` that starts with a BOM. This affects how many users MATERIAL 1 reaches, but not that `find` and `apply_to` disagree.
- `runbook check`. I did not establish whether this book uses the mdbook-runbooks theme. mdBook pages are outside this lens beyond the message comparisons above.

ZERO_CHANGES_REQUIRED:
- no
